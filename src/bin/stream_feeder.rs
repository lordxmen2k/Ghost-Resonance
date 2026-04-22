// GHOST MIL-INT: Real-Time Stream Feeder
// Copyright (c) 2026 TICO INTERNET LLC
//
// Simulates live intelligence feed ingestion for dashboard demonstration.
// Streams synthetic ACLED-schema events via WebSocket and supports CSV/JSON batch export.

use std::time::Duration;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::fs::File;
use std::io::{BufWriter, Write};
use tokio::sync::broadcast;
use tokio::time::{interval, sleep};
use chrono::{Utc, NaiveDate, Duration as ChronoDuration};
use serde::{Serialize, Deserialize};
use tracing::info;
use rand::Rng;
use rand::distributions::{WeightedIndex, Distribution};
use clap::{Parser, Subcommand};

// WebSocket server imports
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use futures_util::{SinkExt, StreamExt};

// ─────────────────────────────────────────────
// CLI
// ─────────────────────────────────────────────

#[derive(Parser)]
#[command(name = "stream_feeder", about = "GHOST MIL-INT Synthetic ACLED Feed")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Stream events over WebSocket in real-time
    Stream {
        #[arg(long, default_value = "9001")]
        port: u16,
    },
    /// Export a static synthetic dataset to CSV or JSON
    Export {
        #[arg(long, default_value = "1000")]
        count: usize,
        #[arg(long, default_value = "output.csv", help = "Output file (.csv or .json)")]
        output: PathBuf,
        /// Start date for generated events (YYYY-MM-DD)
        #[arg(long, default_value = "2023-01-01")]
        start_date: String,
        /// End date for generated events (YYYY-MM-DD)
        #[arg(long, default_value = "2024-12-31")]
        end_date: String,
    },
}

// ─────────────────────────────────────────────
// Core ACLED-schema event (single source of truth)
// ─────────────────────────────────────────────

/// Full ACLED-compatible event record.
/// Used for both WebSocket streaming and CSV/JSON export.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AcledEvent {
    pub event_id_cnty: String,
    pub event_date: String,
    pub year: i32,
    pub time_precision: u8,
    pub event_type: String,
    pub sub_event_type: String,
    pub actor1: String,
    pub assoc_actor_1: Option<String>,
    pub inter1: u8,
    pub actor2: Option<String>,
    pub assoc_actor_2: Option<String>,
    pub inter2: Option<u8>,
    pub interaction: u8,
    pub civilian_targeting: Option<String>,
    pub iso: u16,
    pub region: String,
    pub country: String,
    pub admin1: String,
    pub admin2: String,
    pub admin3: String,
    pub location: String,
    pub latitude: f64,
    pub longitude: f64,
    pub geo_precision: u8,
    pub source: String,
    pub source_scale: String,
    pub notes: String,
    pub fatalities: u32,
    pub tags: Option<String>,
    pub timestamp: String,
    // Extra: used by stream mode only, omitted from CSV
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resonance_score: Option<f64>,
}

// ─────────────────────────────────────────────
// WebSocket stream envelope
// ─────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StreamEvent {
    pub event_type: String,   // "new_event" | "resonance_alert"
    pub timestamp: String,
    pub data: AcledEvent,
}

// ─────────────────────────────────────────────
// Country definitions
// ─────────────────────────────────────────────

#[derive(Clone, Debug)]
struct CountryProfile {
    iso: u16,
    code: String,
    name: String,
    region: String,
    center_lat: f64,
    center_lon: f64,
    event_rate: f64, // events per minute (stream mode)
    actors: Vec<ActorDef>,
    admin1_regions: Vec<AdminRegion>,
}

#[derive(Clone, Debug)]
struct ActorDef {
    name: String,
    inter_code: u8, // ACLED inter1 code
}

#[derive(Clone, Debug)]
struct AdminRegion {
    admin1: String,
    admin2: String,
    admin3: String,
    location: String,
    lat: f64,
    lon: f64,
}

fn build_countries() -> Vec<CountryProfile> {
    vec![
        // ── Afghanistan ──────────────────────────────
        CountryProfile {
            iso: 4,
            code: "AFG".to_string(),
            name: "Afghanistan".to_string(),
            region: "Southern Asia".to_string(),
            center_lat: 33.93911,
            center_lon: 67.709953,
            event_rate: 3.5,
            actors: vec![
                ActorDef { name: "Afghan National Army".to_string(), inter_code: 1 },
                ActorDef { name: "Taliban".to_string(), inter_code: 2 },
                ActorDef { name: "Islamic State (ISKP)".to_string(), inter_code: 2 },
                ActorDef { name: "Haqqani Network".to_string(), inter_code: 2 },
                ActorDef { name: "Civilians (Afghanistan)".to_string(), inter_code: 7 },
                ActorDef { name: "Afghan Local Police".to_string(), inter_code: 1 },
                ActorDef { name: "US Forces - Afghanistan".to_string(), inter_code: 1 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "Kabul".to_string(), admin2: "Kabul".to_string(), admin3: "Bagrami".to_string(), location: "Kabul".to_string(), lat: 34.5553, lon: 69.2075 },
                AdminRegion { admin1: "Kandahar".to_string(), admin2: "Kandahar".to_string(), admin3: "Dand".to_string(), location: "Kandahar".to_string(), lat: 31.6289, lon: 65.7372 },
                AdminRegion { admin1: "Helmand".to_string(), admin2: "Lashkar Gah".to_string(), admin3: "Nahr-e Seraj".to_string(), location: "Lashkar Gah".to_string(), lat: 31.5932, lon: 64.3701 },
                AdminRegion { admin1: "Nangarhar".to_string(), admin2: "Jalalabad".to_string(), admin3: "Behsud".to_string(), location: "Jalalabad".to_string(), lat: 34.4415, lon: 70.4360 },
                AdminRegion { admin1: "Herat".to_string(), admin2: "Herat".to_string(), admin3: "Injil".to_string(), location: "Herat".to_string(), lat: 34.3529, lon: 62.2040 },
                AdminRegion { admin1: "Kunduz".to_string(), admin2: "Kunduz".to_string(), admin3: "Imam Sahib".to_string(), location: "Kunduz".to_string(), lat: 36.7285, lon: 68.8681 },
            ],
        },
        // ── Iraq ────────────────────────────────────
        CountryProfile {
            iso: 368,
            code: "IRQ".to_string(),
            name: "Iraq".to_string(),
            region: "Middle East".to_string(),
            center_lat: 33.223191,
            center_lon: 43.679291,
            event_rate: 2.8,
            actors: vec![
                ActorDef { name: "Iraqi Security Forces".to_string(), inter_code: 1 },
                ActorDef { name: "Islamic State (Iraq)".to_string(), inter_code: 2 },
                ActorDef { name: "Popular Mobilization Forces".to_string(), inter_code: 2 },
                ActorDef { name: "Kurdish Peshmerga".to_string(), inter_code: 1 },
                ActorDef { name: "Civilians (Iraq)".to_string(), inter_code: 7 },
                ActorDef { name: "Protesters (Iraq)".to_string(), inter_code: 6 },
                ActorDef { name: "Kata'ib Hezbollah".to_string(), inter_code: 2 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "Baghdad".to_string(), admin2: "Baghdad".to_string(), admin3: "Al-Karkh".to_string(), location: "Baghdad".to_string(), lat: 33.3152, lon: 44.3661 },
                AdminRegion { admin1: "Mosul".to_string(), admin2: "Nineveh".to_string(), admin3: "Al-Hamdaniya".to_string(), location: "Mosul".to_string(), lat: 36.3350, lon: 43.1189 },
                AdminRegion { admin1: "Basra".to_string(), admin2: "Basra".to_string(), admin3: "Al-Zubair".to_string(), location: "Basra".to_string(), lat: 30.5085, lon: 47.7804 },
                AdminRegion { admin1: "Anbar".to_string(), admin2: "Ramadi".to_string(), admin3: "Al-Fallujah".to_string(), location: "Ramadi".to_string(), lat: 33.4252, lon: 43.2999 },
                AdminRegion { admin1: "Kirkuk".to_string(), admin2: "Kirkuk".to_string(), admin3: "Daquq".to_string(), location: "Kirkuk".to_string(), lat: 35.4681, lon: 44.3922 },
                AdminRegion { admin1: "Diyala".to_string(), admin2: "Baquba".to_string(), admin3: "Al-Muqdadiya".to_string(), location: "Baquba".to_string(), lat: 33.7450, lon: 44.6400 },
            ],
        },
        // ── Syria ────────────────────────────────────
        CountryProfile {
            iso: 760,
            code: "SYR".to_string(),
            name: "Syria".to_string(),
            region: "Middle East".to_string(),
            center_lat: 34.802075,
            center_lon: 38.996815,
            event_rate: 4.2,
            actors: vec![
                ActorDef { name: "Syrian Arab Army".to_string(), inter_code: 1 },
                ActorDef { name: "Hayat Tahrir al-Sham".to_string(), inter_code: 2 },
                ActorDef { name: "Syrian Democratic Forces".to_string(), inter_code: 1 },
                ActorDef { name: "Islamic State (Syria)".to_string(), inter_code: 2 },
                ActorDef { name: "Russian Forces - Syria".to_string(), inter_code: 1 },
                ActorDef { name: "Free Syrian Army".to_string(), inter_code: 2 },
                ActorDef { name: "Civilians (Syria)".to_string(), inter_code: 7 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "Aleppo".to_string(), admin2: "Aleppo".to_string(), admin3: "As-Safira".to_string(), location: "Aleppo".to_string(), lat: 36.2021, lon: 37.1343 },
                AdminRegion { admin1: "Idlib".to_string(), admin2: "Idlib".to_string(), admin3: "Maarat al-Numan".to_string(), location: "Idlib".to_string(), lat: 35.9306, lon: 36.6339 },
                AdminRegion { admin1: "Deir ez-Zor".to_string(), admin2: "Deir ez-Zor".to_string(), admin3: "Al-Mayadeen".to_string(), location: "Deir ez-Zor".to_string(), lat: 35.3360, lon: 40.1409 },
                AdminRegion { admin1: "Homs".to_string(), admin2: "Homs".to_string(), admin3: "Al-Qusayr".to_string(), location: "Homs".to_string(), lat: 34.7324, lon: 36.7137 },
                AdminRegion { admin1: "Raqqa".to_string(), admin2: "Raqqa".to_string(), admin3: "Tabqa".to_string(), location: "Raqqa".to_string(), lat: 35.9525, lon: 39.0058 },
                AdminRegion { admin1: "Daraa".to_string(), admin2: "Daraa".to_string(), admin3: "Tafas".to_string(), location: "Daraa".to_string(), lat: 32.6243, lon: 36.1021 },
            ],
        },
        // ── Yemen ────────────────────────────────────
        CountryProfile {
            iso: 887,
            code: "YEM".to_string(),
            name: "Yemen".to_string(),
            region: "Middle East".to_string(),
            center_lat: 15.552727,
            center_lon: 48.516388,
            event_rate: 3.0,
            actors: vec![
                ActorDef { name: "Houthi Movement (Ansar Allah)".to_string(), inter_code: 2 },
                ActorDef { name: "Yemeni Government Forces".to_string(), inter_code: 1 },
                ActorDef { name: "Saudi-led Coalition".to_string(), inter_code: 1 },
                ActorDef { name: "Southern Transitional Council".to_string(), inter_code: 2 },
                ActorDef { name: "Al-Qaeda in the Arabian Peninsula".to_string(), inter_code: 2 },
                ActorDef { name: "Civilians (Yemen)".to_string(), inter_code: 7 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "Sanaa".to_string(), admin2: "Sanaa City".to_string(), admin3: "Al-Azraqain".to_string(), location: "Sanaa".to_string(), lat: 15.3694, lon: 44.1910 },
                AdminRegion { admin1: "Hodeidah".to_string(), admin2: "Al-Hodeidah".to_string(), admin3: "Beit al-Faqih".to_string(), location: "Hodeidah".to_string(), lat: 14.7978, lon: 42.9554 },
                AdminRegion { admin1: "Marib".to_string(), admin2: "Marib City".to_string(), admin3: "Harib".to_string(), location: "Marib".to_string(), lat: 15.4638, lon: 45.3223 },
                AdminRegion { admin1: "Taizz".to_string(), admin2: "Taizz".to_string(), admin3: "Al-Mudhaffar".to_string(), location: "Taizz".to_string(), lat: 13.5791, lon: 44.0209 },
                AdminRegion { admin1: "Aden".to_string(), admin2: "Aden".to_string(), admin3: "Crater".to_string(), location: "Aden".to_string(), lat: 12.7797, lon: 45.0187 },
                AdminRegion { admin1: "Hajjah".to_string(), admin2: "Harad".to_string(), admin3: "Midi".to_string(), location: "Harad".to_string(), lat: 16.1060, lon: 42.9717 },
            ],
        },
        // ── Somalia ──────────────────────────────────
        CountryProfile {
            iso: 706,
            code: "SOM".to_string(),
            name: "Somalia".to_string(),
            region: "Eastern Africa".to_string(),
            center_lat: 5.152149,
            center_lon: 46.199616,
            event_rate: 2.2,
            actors: vec![
                ActorDef { name: "Al-Shabaab".to_string(), inter_code: 2 },
                ActorDef { name: "Somali National Army".to_string(), inter_code: 1 },
                ActorDef { name: "AMISOM/ATMIS Forces".to_string(), inter_code: 1 },
                ActorDef { name: "Islamic State (Somalia)".to_string(), inter_code: 2 },
                ActorDef { name: "Somali Police Force".to_string(), inter_code: 1 },
                ActorDef { name: "Civilians (Somalia)".to_string(), inter_code: 7 },
                ActorDef { name: "Clan Militia (Hawiye)".to_string(), inter_code: 3 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "Banaadir".to_string(), admin2: "Mogadishu".to_string(), admin3: "Hamar Weyne".to_string(), location: "Mogadishu".to_string(), lat: 2.0469, lon: 45.3182 },
                AdminRegion { admin1: "Lower Shabelle".to_string(), admin2: "Marka".to_string(), admin3: "Qoryooley".to_string(), location: "Marka".to_string(), lat: 1.7148, lon: 44.7728 },
                AdminRegion { admin1: "Middle Jubba".to_string(), admin2: "Bu'aale".to_string(), admin3: "Saakow".to_string(), location: "Bu'aale".to_string(), lat: 1.0830, lon: 42.5836 },
                AdminRegion { admin1: "Puntland".to_string(), admin2: "Bosaso".to_string(), admin3: "Iskushuban".to_string(), location: "Bosaso".to_string(), lat: 11.2842, lon: 49.1816 },
                AdminRegion { admin1: "Gedo".to_string(), admin2: "Luuq".to_string(), admin3: "Baardheere".to_string(), location: "Luuq".to_string(), lat: 3.8000, lon: 42.5494 },
            ],
        },
        // ── Democratic Republic of Congo ─────────────
        CountryProfile {
            iso: 180,
            code: "COD".to_string(),
            name: "Democratic Republic of Congo".to_string(),
            region: "Central Africa".to_string(),
            center_lat: -4.038333,
            center_lon: 21.758664,
            event_rate: 2.5,
            actors: vec![
                ActorDef { name: "FARDC (DRC Army)".to_string(), inter_code: 1 },
                ActorDef { name: "M23".to_string(), inter_code: 2 },
                ActorDef { name: "Allied Democratic Forces".to_string(), inter_code: 2 },
                ActorDef { name: "FDLR".to_string(), inter_code: 2 },
                ActorDef { name: "Raia Mutomboki Militia".to_string(), inter_code: 3 },
                ActorDef { name: "Civilians (DRC)".to_string(), inter_code: 7 },
                ActorDef { name: "MONUSCO".to_string(), inter_code: 1 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "North Kivu".to_string(), admin2: "Goma".to_string(), admin3: "Nyiragongo".to_string(), location: "Goma".to_string(), lat: -1.6596, lon: 29.2215 },
                AdminRegion { admin1: "South Kivu".to_string(), admin2: "Bukavu".to_string(), admin3: "Uvira".to_string(), location: "Bukavu".to_string(), lat: -2.5085, lon: 28.8608 },
                AdminRegion { admin1: "Ituri".to_string(), admin2: "Bunia".to_string(), admin3: "Irumu".to_string(), location: "Bunia".to_string(), lat: 1.5596, lon: 30.2496 },
                AdminRegion { admin1: "Tanganyika".to_string(), admin2: "Kalemie".to_string(), admin3: "Manono".to_string(), location: "Kalemie".to_string(), lat: -5.9360, lon: 29.1943 },
                AdminRegion { admin1: "Kasai".to_string(), admin2: "Tshikapa".to_string(), admin3: "Ilebo".to_string(), location: "Tshikapa".to_string(), lat: -6.4167, lon: 20.8000 },
            ],
        },
        // ── Sudan ────────────────────────────────────
        CountryProfile {
            iso: 729,
            code: "SDN".to_string(),
            name: "Sudan".to_string(),
            region: "Northern Africa".to_string(),
            center_lat: 12.862807,
            center_lon: 30.217636,
            event_rate: 2.0,
            actors: vec![
                ActorDef { name: "Sudanese Armed Forces".to_string(), inter_code: 1 },
                ActorDef { name: "Rapid Support Forces".to_string(), inter_code: 2 },
                ActorDef { name: "Sudan Liberation Army".to_string(), inter_code: 2 },
                ActorDef { name: "Janjaweed Militia".to_string(), inter_code: 3 },
                ActorDef { name: "Civilians (Sudan)".to_string(), inter_code: 7 },
                ActorDef { name: "Protesters (Sudan)".to_string(), inter_code: 6 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "Khartoum".to_string(), admin2: "Khartoum".to_string(), admin3: "Omdurman".to_string(), location: "Khartoum".to_string(), lat: 15.5007, lon: 32.5599 },
                AdminRegion { admin1: "Darfur".to_string(), admin2: "El Fasher".to_string(), admin3: "Kebkabiya".to_string(), location: "El Fasher".to_string(), lat: 13.6278, lon: 25.3492 },
                AdminRegion { admin1: "South Kordofan".to_string(), admin2: "Kadugli".to_string(), admin3: "Abu Jubayha".to_string(), location: "Kadugli".to_string(), lat: 11.0089, lon: 29.7169 },
                AdminRegion { admin1: "Blue Nile".to_string(), admin2: "Damazin".to_string(), admin3: "Bau".to_string(), location: "Damazin".to_string(), lat: 11.7893, lon: 34.3575 },
                AdminRegion { admin1: "Kassala".to_string(), admin2: "Kassala".to_string(), admin3: "Telkok".to_string(), location: "Kassala".to_string(), lat: 15.4611, lon: 36.3994 },
            ],
        },
        // ── Myanmar ──────────────────────────────────
        CountryProfile {
            iso: 104,
            code: "MMR".to_string(),
            name: "Myanmar".to_string(),
            region: "South-Eastern Asia".to_string(),
            center_lat: 21.913965,
            center_lon: 95.956223,
            event_rate: 2.8,
            actors: vec![
                ActorDef { name: "Tatmadaw (Myanmar Army)".to_string(), inter_code: 1 },
                ActorDef { name: "People's Defence Force".to_string(), inter_code: 2 },
                ActorDef { name: "Kachin Independence Army".to_string(), inter_code: 2 },
                ActorDef { name: "Arakan Army".to_string(), inter_code: 2 },
                ActorDef { name: "Karen National Union".to_string(), inter_code: 2 },
                ActorDef { name: "Civilians (Myanmar)".to_string(), inter_code: 7 },
                ActorDef { name: "Protesters (Myanmar)".to_string(), inter_code: 6 },
            ],
            admin1_regions: vec![
                AdminRegion { admin1: "Sagaing".to_string(), admin2: "Sagaing".to_string(), admin3: "Shwebo".to_string(), location: "Sagaing".to_string(), lat: 21.8780, lon: 95.9809 },
                AdminRegion { admin1: "Mandalay".to_string(), admin2: "Mandalay".to_string(), admin3: "Amarapura".to_string(), location: "Mandalay".to_string(), lat: 21.9588, lon: 96.0891 },
                AdminRegion { admin1: "Kachin".to_string(), admin2: "Myitkyina".to_string(), admin3: "Mogaung".to_string(), location: "Myitkyina".to_string(), lat: 25.3839, lon: 97.3954 },
                AdminRegion { admin1: "Rakhine".to_string(), admin2: "Sittwe".to_string(), admin3: "Maungdaw".to_string(), location: "Sittwe".to_string(), lat: 20.1380, lon: 92.8987 },
                AdminRegion { admin1: "Yangon".to_string(), admin2: "Yangon".to_string(), admin3: "Insein".to_string(), location: "Yangon".to_string(), lat: 16.8661, lon: 96.1951 },
            ],
        },
    ]
}

// ─────────────────────────────────────────────
// Event type taxonomy (ACLED-aligned)
// ─────────────────────────────────────────────

struct EventTypeDef {
    category: &'static str,
    sub_types: &'static [&'static str],
    weight: f64,
    avg_fatalities: f64,
    civilian_targeting: Option<&'static str>,
}

fn event_types() -> Vec<EventTypeDef> {
    vec![
        EventTypeDef {
            category: "Battles",
            sub_types: &["Armed clash", "Attack", "Government regains territory", "Non-state actor overtakes territory"],
            weight: 0.25,
            avg_fatalities: 8.5,
            civilian_targeting: None,
        },
        EventTypeDef {
            category: "Violence against civilians",
            sub_types: &["Attack", "Abduction/forced disappearance", "Sexual violence"],
            weight: 0.20,
            avg_fatalities: 4.2,
            civilian_targeting: Some("Civilian targeting"),
        },
        EventTypeDef {
            category: "Explosions/Remote violence",
            sub_types: &["Air/drone strike", "Suicide bomb", "Shelling/artillery/missile attack", "Remote explosive/landmine/IED", "Grenade"],
            weight: 0.20,
            avg_fatalities: 6.8,
            civilian_targeting: None,
        },
        EventTypeDef {
            category: "Protests",
            sub_types: &["Peaceful protest", "Protest with intervention", "Excessive force against protesters"],
            weight: 0.15,
            avg_fatalities: 0.3,
            civilian_targeting: None,
        },
        EventTypeDef {
            category: "Strategic developments",
            sub_types: &["Looting/property destruction", "Arrests", "Agreement", "Headquarters or base established", "Non-violent transfer of territory"],
            weight: 0.12,
            avg_fatalities: 0.1,
            civilian_targeting: None,
        },
        EventTypeDef {
            category: "Riots",
            sub_types: &["Violent demonstration", "Mob violence"],
            weight: 0.08,
            avg_fatalities: 1.8,
            civilian_targeting: None,
        },
    ]
}

// ─────────────────────────────────────────────
// Event generator
// ─────────────────────────────────────────────

fn generate_event(
    country: &CountryProfile,
    sequence: u64,
    rng: &mut impl Rng,
    date: Option<&str>,
) -> AcledEvent {
    let et = event_types();
    let type_idx = WeightedIndex::new(et.iter().map(|e| e.weight)).unwrap();
    let chosen = &et[type_idx.sample(rng)];
    let sub_type = chosen.sub_types[rng.gen_range(0..chosen.sub_types.len())];

    // Pick region
    let region = &country.admin1_regions[rng.gen_range(0..country.admin1_regions.len())];

    // Jitter around admin region centroid (±0.5°)
    let lat = region.lat + rng.gen_range(-0.5..0.5_f64);
    let lon = region.lon + rng.gen_range(-0.5..0.5_f64);

    // Country-specific actors
    let actor1_def = &country.actors[rng.gen_range(0..country.actors.len())];
    let actor2_def = if rng.gen_bool(0.65) {
        Some(&country.actors[rng.gen_range(0..country.actors.len())])
    } else {
        None
    };

    let inter1 = actor1_def.inter_code;
    let inter2 = actor2_def.map(|a| a.inter_code);
    let interaction = match (inter1, inter2) {
        (1, Some(1)) => 11,
        (1, Some(2)) => 12,
        (1, Some(7)) => 17,
        (2, Some(2)) => 22,
        (2, Some(7)) => 27,
        (6, Some(1)) => 16,
        (6, _)       => 60,
        _            => inter2.map(|i| inter1 * 10 + i).unwrap_or(inter1 as u8 * 10),
    };

    let fatalities = {
        let raw = (rng.gen::<f64>() * chosen.avg_fatalities * 2.0).round() as u32;
        raw.min(200)
    };

    let event_date = date
        .map(|d| d.to_string())
        .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string());

    let year: i32 = event_date[..4].parse().unwrap_or(2024);

    let notes = format!(
        "{} involving {} in {} ({}), {}.",
        chosen.category,
        actor1_def.name,
        region.location,
        region.admin1,
        country.name
    );

    AcledEvent {
        event_id_cnty: format!("{}{}", country.code, sequence),
        event_date,
        year,
        time_precision: rng.gen_range(1..=3),
        event_type: chosen.category.to_string(),
        sub_event_type: sub_type.to_string(),
        actor1: actor1_def.name.clone(),
        assoc_actor_1: None,
        inter1,
        actor2: actor2_def.map(|a| a.name.clone()),
        assoc_actor_2: None,
        inter2,
        interaction,
        civilian_targeting: chosen.civilian_targeting.map(|s| s.to_string()),
        iso: country.iso,
        region: country.region.clone(),
        country: country.name.clone(),
        admin1: region.admin1.clone(),
        admin2: region.admin2.clone(),
        admin3: region.admin3.clone(),
        location: region.location.clone(),
        latitude: lat,
        longitude: lon,
        geo_precision: rng.gen_range(1..=3),
        source: "Synthetic Feed (GHOST MIL-INT)".to_string(),
        source_scale: "National".to_string(),
        notes,
        fatalities,
        tags: None,
        timestamp: Utc::now().to_rfc3339(),
        resonance_score: None,
    }
}

// ─────────────────────────────────────────────
// Batch export
// ─────────────────────────────────────────────

fn export_dataset(count: usize, output: &PathBuf, start_date: &str, end_date: &str) -> Result<(), Box<dyn std::error::Error>> {
    let countries = build_countries();
    let mut rng = rand::thread_rng();

    let start = NaiveDate::parse_from_str(start_date, "%Y-%m-%d")?;
    let end   = NaiveDate::parse_from_str(end_date,   "%Y-%m-%d")?;
    let days  = (end - start).num_days().max(1);

    let file = File::create(output)?;
    let mut writer = BufWriter::new(file);

    let ext = output.extension().and_then(|e| e.to_str()).unwrap_or("csv");

    if ext == "json" {
        // JSON array export
        let mut events = Vec::with_capacity(count);
        for seq in 0..count as u64 {
            let country = &countries[rng.gen_range(0..countries.len())];
            let offset  = rng.gen_range(0..=days);
            let date    = (start + ChronoDuration::days(offset)).format("%Y-%m-%d").to_string();
            events.push(generate_event(country, seq + 1, &mut rng, Some(&date)));
        }
        serde_json::to_writer_pretty(&mut writer, &events)?;
        info!("[EXPORT] Wrote {} events → {}", count, output.display());
    } else {
        // CSV export — write header manually to match ACLED column order
        writeln!(writer, "event_id_cnty,event_date,year,time_precision,event_type,sub_event_type,\
actor1,assoc_actor_1,inter1,actor2,assoc_actor_2,inter2,interaction,civilian_targeting,\
iso,region,country,admin1,admin2,admin3,location,latitude,longitude,geo_precision,\
source,source_scale,notes,fatalities,tags,timestamp")?;

        for seq in 0..count as u64 {
            let country = &countries[rng.gen_range(0..countries.len())];
            let offset  = rng.gen_range(0..=days);
            let date    = (start + ChronoDuration::days(offset)).format("%Y-%m-%d").to_string();
            let e       = generate_event(country, seq + 1, &mut rng, Some(&date));

            writeln!(
                writer,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.6},{},{},{},{},{},{},{}".
                e.event_id_cnty, e.event_date, e.year, e.time_precision,
                e.event_type, e.sub_event_type,
                csv_field(&e.actor1),
                csv_field(&e.assoc_actor_1.unwrap_or_default()),
                e.inter1,
                csv_field(&e.actor2.unwrap_or_default()),
                csv_field(&e.assoc_actor_2.unwrap_or_default()),
                e.inter2.map(|v| v.to_string()).unwrap_or_default(),
                e.interaction,
                csv_field(&e.civilian_targeting.unwrap_or_default()),
                e.iso, e.region, e.country,
                e.admin1, e.admin2, e.admin3,
                csv_field(&e.location),
                e.latitude, e.longitude, e.geo_precision,
                csv_field(&e.source),
                csv_field(&e.source_scale),
                csv_field(&e.notes),
                e.fatalities,
                csv_field(&e.tags.unwrap_or_default()),
                e.timestamp,
            )?;
        }
        info!("[EXPORT] Wrote {} events → {}", count, output.display());
    }

    Ok(())
}

/// Wrap a CSV field in quotes if it contains commas or quotes
fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

// ─────────────────────────────────────────────
// Stream feeder
// ─────────────────────────────────────────────

pub struct StreamFeeder {
    event_tx: broadcast::Sender<StreamEvent>,
    countries: Vec<CountryProfile>,
}

impl StreamFeeder {
    pub fn new() -> Self {
        let (event_tx, _) = broadcast::channel(2000);
        StreamFeeder {
            event_tx,
            countries: build_countries(),
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<StreamEvent> {
        self.event_tx.subscribe()
    }

    pub async fn start_streaming(&mut self) {
        info!("[STREAM] Starting real-time ACLED synthetic feed");
        let mut handles = vec![];
        let mut seq_offset: u64 = 1;

        for country in self.countries.drain(..) {
            let tx = self.event_tx.clone();
            let handle = tokio::spawn(Self::country_stream(country, tx, seq_offset));
            handles.push(handle);
            seq_offset += 100_000;
        }

        for handle in handles {
            let _ = handle.await;
        }
    }

    async fn country_stream(
        country: CountryProfile,
        tx: broadcast::Sender<StreamEvent>,
        start_seq: u64,
    ) {
        let mut sequence = start_seq;
        let interval_ms = (60_000.0 / country.event_rate) as u64;
        let mut ticker = interval(Duration::from_millis(interval_ms));

        info!("[STREAM] {}: {:.1} events/min ({}ms interval)",
            country.name, country.event_rate, interval_ms);

        loop {
            ticker.tick().await;

            let (stream_event, maybe_alert) = {
                let mut rng = rand::thread_rng();
                let mut event = generate_event(&country, sequence, &mut rng, None);

                let resonance: f64 = rng.gen_range(0.3..0.95);
                event.resonance_score = Some(resonance);

                let alert_data = if rng.gen_bool(0.08) {
                    Some((
                        event.latitude  + rng.gen_range(-0.1..0.1_f64),
                        event.longitude + rng.gen_range(-0.1..0.1_f64),
                        rng.gen_range(0.85..0.99_f64),
                        rng.gen_range(10_000u32..99_999u32),
                    ))
                } else {
                    None
                };

                let se = StreamEvent {
                    event_type: "new_event".to_string(),
                    timestamp: Utc::now().to_rfc3339(),
                    data: event,
                };
                (se, alert_data)
            };

            let _ = tx.send(stream_event);
            sequence += 1;

            if let Some((lat, lon, resonance, pattern_id)) = maybe_alert {
                sleep(Duration::from_millis(400)).await;

                let mut alert_data = generate_event(&country, sequence, &mut rand::thread_rng(), None);
                alert_data.latitude  = lat;
                alert_data.longitude = lon;
                alert_data.fatalities = 0;
                alert_data.event_type = "Resonance Alert".to_string();
                alert_data.sub_event_type = "Pattern Match".to_string();
                alert_data.actor1 = "System".to_string();
                alert_data.actor2 = None;
                alert_data.notes = format!(
                    "High resonance ({:.3}) with historical pattern {}", resonance, pattern_id
                );
                alert_data.resonance_score = Some(resonance);
                alert_data.event_id_cnty = format!("{}-ALERT-{}", country.code, sequence);

                let alert_event = StreamEvent {
                    event_type: "resonance_alert".to_string(),
                    timestamp: Utc::now().to_rfc3339(),
                    data: alert_data,
                };

                let _ = tx.send(alert_event);
            }
        }
    }
}

// ─────────────────────────────────────────────
// Main
// ─────────────────────────────────────────────

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();

    info!("╔════════════════════════════════════════════════════════════╗");
    info!("║  GHOST MIL-INT  ·  Synthetic ACLED Feed                   ║");
    info!("╚════════════════════════════════════════════════════════════╝");

    let cli = Cli::parse();

    match cli.command {
        Command::Export { count, output, start_date, end_date } => {
            info!("[EXPORT] Generating {} events ({} → {}) → {}",
                count, start_date, end_date, output.display());
            export_dataset(count, &output, &start_date, &end_date)?;
            info!("[EXPORT] Done.");
        }

        Command::Stream { port } => {
            let addr: SocketAddr = format!("0.0.0.0:{}", port).parse()?;
            let feeder = StreamFeeder::new();

            let listener = TcpListener::bind(&addr).await?;
            info!("[WS] Listening on ws://{}", addr);
            info!("[WS] Dashboard → ws://localhost:{}/feed", port);

            // Spawn the event generator
            let mut feeder_gen = StreamFeeder::new();
            tokio::spawn(async move {
                feeder_gen.start_streaming().await;
            });

            // Console logger
            let mut console_rx = feeder.subscribe();
            tokio::spawn(async move {
                while let Ok(ev) = console_rx.recv().await {
                    match ev.event_type.as_str() {
                        "new_event" => info!(
                            "[EVENT] {} | {} | {} | {} fatal | resonance={:.2}",
                            ev.data.event_id_cnty, ev.data.event_type,
                            ev.data.country, ev.data.fatalities,
                            ev.data.resonance_score.unwrap_or(0.0)
                        ),
                        "resonance_alert" => info!(
                            "[ALERT] {} | {} | score={:.3}",
                            ev.data.event_id_cnty, ev.data.notes,
                            ev.data.resonance_score.unwrap_or(0.0)
                        ),
                        _ => {}
                    }
                }
            });

            // Accept WebSocket connections
            loop {
                let (stream, peer_addr) = listener.accept().await?;
                info!("[WS] Connection from {}", peer_addr);
                let mut rx = feeder.subscribe();

                tokio::spawn(async move {
                    let ws_stream = match accept_async(stream).await {
                        Ok(ws) => ws,
                        Err(e) => { eprintln!("[WS] Handshake error: {}", e); return; }
                    };

                    let (mut ws_tx, mut ws_rx) = ws_stream.split();

                    loop {
                        tokio::select! {
                            Ok(ev) = rx.recv() => {
                                let msg = serde_json::to_string(&ev).unwrap();
                                if ws_tx.send(
                                    tokio_tungstenite::tungstenite::Message::Text(msg)
                                ).await.is_err() {
                                    info!("[WS] Client {} disconnected", peer_addr);
                                    break;
                                }
                            }
                            Some(Ok(_)) = ws_rx.next() => { /* keep-alive */ }
                            else => {
                                info!("[WS] Client {} disconnected", peer_addr);
                                break;
                            }
                        }
                    }
                });
            }
        }
    }
}