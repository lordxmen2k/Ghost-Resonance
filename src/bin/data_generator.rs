// GHOST MIL-INT: Synthetic Data Generator
// Copyright (c) 2026 TICO INTERNET LLC
//
// Generates realistic ACLED-style synthetic data for demonstration purposes.
// Uses statistical distributions matching real conflict patterns.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use rand::distributions::{Distribution, WeightedIndex};
use rand::rngs::StdRng;
use rand::SeedableRng;
use rand::Rng;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc, Duration, NaiveDate};
use tracing::{info, debug};

/// Synthetic ACLED-style event
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyntheticEvent {
    pub event_id: String,
    pub event_date: String,
    pub year: i32,
    pub event_type: String,
    pub sub_event_type: String,
    pub actor1: String,
    pub actor2: Option<String>,
    pub country: String,
    pub admin1: String,  // Province/state
    pub admin2: String,  // District
    pub admin3: String,  // City/town
    pub latitude: f64,
    pub longitude: f64,
    pub notes: String,
    pub fatalities: u32,
    pub source: String,
}

/// Data generator configuration
pub struct DataGenerator {
    rng: StdRng,
    countries: Vec<CountryProfile>,
    event_types: Vec<EventTypeProfile>,
    actors: Vec<ActorProfile>,
}

#[derive(Clone, Debug)]
struct CountryProfile {
    name: String,
    code: String,
    center_lat: f64,
    center_lon: f64,
    radius_km: f64,
    provinces: Vec<String>,
    conflict_intensity: f64, // 0.0 - 1.0
}

#[derive(Clone, Debug)]
struct EventTypeProfile {
    name: String,
    weight: f64,
    subtypes: Vec<(String, f64)>,
    avg_fatalities: f64,
    fatality_variance: f64,
}

#[derive(Clone, Debug)]
struct ActorProfile {
    name: String,
    actor_type: String,
    countries: Vec<String>,
    activity_level: f64,
}

impl DataGenerator {
    pub fn new(seed: u64) -> Self {
        let rng = StdRng::seed_from_u64(seed);
        
        DataGenerator {
            rng,
            countries: Self::init_countries(),
            event_types: Self::init_event_types(),
            actors: Self::init_actors(),
        }
    }
    
    fn init_countries() -> Vec<CountryProfile> {
        vec![
            CountryProfile {
                name: "Afghanistan".to_string(),
                code: "AFG".to_string(),
                center_lat: 33.93911,
                center_lon: 67.709953,
                radius_km: 800.0,
                provinces: vec![
                    "Kabul".to_string(), "Kandahar".to_string(), "Herat".to_string(),
                    "Balkh".to_string(), "Nangarhar".to_string(), "Helmand".to_string(),
                    "Kunduz".to_string(), "Baghlan".to_string(), "Ghazni".to_string(),
                ],
                conflict_intensity: 0.85,
            },
            CountryProfile {
                name: "Iraq".to_string(),
                code: "IRQ".to_string(),
                center_lat: 33.223191,
                center_lon: 43.679291,
                radius_km: 600.0,
                provinces: vec![
                    "Baghdad".to_string(), "Mosul".to_string(), "Basra".to_string(),
                    "Anbar".to_string(), "Diyala".to_string(), "Saladin".to_string(),
                    "Kirkuk".to_string(), "Nineveh".to_string(),
                ],
                conflict_intensity: 0.75,
            },
            CountryProfile {
                name: "Syria".to_string(),
                code: "SYR".to_string(),
                center_lat: 34.802075,
                center_lon: 38.996815,
                radius_km: 350.0,
                provinces: vec![
                    "Damascus".to_string(), "Aleppo".to_string(), "Homs".to_string(),
                    "Hama".to_string(), "Idlib".to_string(), "Raqqa".to_string(),
                    "Deir ez-Zor".to_string(), "Daraa".to_string(),
                ],
                conflict_intensity: 0.90,
            },
            CountryProfile {
                name: "Yemen".to_string(),
                code: "YEM".to_string(),
                center_lat: 15.552727,
                center_lon: 48.516388,
                radius_km: 500.0,
                provinces: vec![
                    "Sanaa".to_string(), "Aden".to_string(), "Taiz".to_string(),
                    "Hodeidah".to_string(), "Marib".to_string(), "Hadramaut".to_string(),
                    "Saada".to_string(), "Al Hudaydah".to_string(),
                ],
                conflict_intensity: 0.80,
            },
            CountryProfile {
                name: "Somalia".to_string(),
                code: "SOM".to_string(),
                center_lat: 5.152149,
                center_lon: 46.199616,
                radius_km: 700.0,
                provinces: vec![
                    "Mogadishu".to_string(), "Kismayo".to_string(), "Baidoa".to_string(),
                    "Galkayo".to_string(), "Garowe".to_string(), "Hargeisa".to_string(),
                    "Bosaso".to_string(), "Beledweyne".to_string(),
                ],
                conflict_intensity: 0.70,
            },
        ]
    }
    
    fn init_event_types() -> Vec<EventTypeProfile> {
        vec![
            EventTypeProfile {
                name: "Battles".to_string(),
                weight: 0.25,
                subtypes: vec![
                    ("Armed clash".to_string(), 0.50),
                    ("Attack".to_string(), 0.30),
                    ("Government regains territory".to_string(), 0.10),
                    ("Non-state actor overtakes territory".to_string(), 0.10),
                ],
                avg_fatalities: 8.5,
                fatality_variance: 15.0,
            },
            EventTypeProfile {
                name: "Violence against civilians".to_string(),
                weight: 0.20,
                subtypes: vec![
                    ("Civilians targeted".to_string(), 0.60),
                    ("Civilian property destruction".to_string(), 0.25),
                    ("Sexual violence".to_string(), 0.10),
                    ("Civilian abduction".to_string(), 0.05),
                ],
                avg_fatalities: 4.2,
                fatality_variance: 8.0,
            },
            EventTypeProfile {
                name: "Explosions/Remote violence".to_string(),
                weight: 0.20,
                subtypes: vec![
                    ("Air/drone strike".to_string(), 0.35),
                    ("Suicide bomb".to_string(), 0.25),
                    ("Shelling/artillery/missile attack".to_string(), 0.25),
                    ("Remote explosive/landmine/IED".to_string(), 0.15),
                ],
                avg_fatalities: 6.8,
                fatality_variance: 12.0,
            },
            EventTypeProfile {
                name: "Protests".to_string(),
                weight: 0.15,
                subtypes: vec![
                    ("Peaceful protest".to_string(), 0.70),
                    ("Protest with intervention".to_string(), 0.20),
                    ("Violent demonstration".to_string(), 0.10),
                ],
                avg_fatalities: 0.8,
                fatality_variance: 3.0,
            },
            EventTypeProfile {
                name: "Strategic developments".to_string(),
                weight: 0.12,
                subtypes: vec![
                    ("Looting/property destruction".to_string(), 0.30),
                    ("Arrests".to_string(), 0.25),
                    ("Agreement".to_string(), 0.20),
                    ("Change to group/activity".to_string(), 0.15),
                    ("Displacement".to_string(), 0.10),
                ],
                avg_fatalities: 0.3,
                fatality_variance: 1.0,
            },
            EventTypeProfile {
                name: "Riots".to_string(),
                weight: 0.08,
                subtypes: vec![
                    ("Violent riot".to_string(), 0.60),
                    ("Mob violence".to_string(), 0.30),
                    ("Violent demonstration".to_string(), 0.10),
                ],
                avg_fatalities: 2.5,
                fatality_variance: 5.0,
            },
        ]
    }
    
    fn init_actors() -> Vec<ActorProfile> {
        vec![
            // State forces
            ActorProfile {
                name: "Government of Afghanistan".to_string(),
                actor_type: "State forces".to_string(),
                countries: vec!["AFG".to_string()],
                activity_level: 0.90,
            },
            ActorProfile {
                name: "Iraqi Security Forces".to_string(),
                actor_type: "State forces".to_string(),
                countries: vec!["IRQ".to_string()],
                activity_level: 0.85,
            },
            ActorProfile {
                name: "Syrian Arab Republic".to_string(),
                actor_type: "State forces".to_string(),
                countries: vec!["SYR".to_string()],
                activity_level: 0.95,
            },
            // Rebel groups
            ActorProfile {
                name: "Taliban".to_string(),
                actor_type: "Rebel group".to_string(),
                countries: vec!["AFG".to_string()],
                activity_level: 0.95,
            },
            ActorProfile {
                name: "Islamic State (ISIS)".to_string(),
                actor_type: "Rebel group".to_string(),
                countries: vec!["IRQ".to_string(), "SYR".to_string()],
                activity_level: 0.75,
            },
            ActorProfile {
                name: "Al-Shabaab".to_string(),
                actor_type: "Rebel group".to_string(),
                countries: vec!["SOM".to_string()],
                activity_level: 0.80,
            },
            ActorProfile {
                name: "Houthi rebels".to_string(),
                actor_type: "Rebel group".to_string(),
                countries: vec!["YEM".to_string()],
                activity_level: 0.85,
            },
            // External forces
            ActorProfile {
                name: "United States".to_string(),
                actor_type: "External/Transnational".to_string(),
                countries: vec!["AFG".to_string(), "IRQ".to_string(), "SYR".to_string()],
                activity_level: 0.60,
            },
            ActorProfile {
                name: "Coalition forces".to_string(),
                actor_type: "External/Transnational".to_string(),
                countries: vec!["IRQ".to_string(), "SYR".to_string()],
                activity_level: 0.50,
            },
            // Civilians
            ActorProfile {
                name: "Civilians".to_string(),
                actor_type: "Civilians".to_string(),
                countries: vec!["AFG".to_string(), "IRQ".to_string(), "SYR".to_string(), 
                              "YEM".to_string(), "SOM".to_string()],
                activity_level: 0.70,
            },
            // Protests
            ActorProfile {
                name: "Protesters".to_string(),
                actor_type: "Protesters".to_string(),
                countries: vec!["AFG".to_string(), "IRQ".to_string(), "SYR".to_string(), 
                              "YEM".to_string(), "SOM".to_string()],
                activity_level: 0.65,
            },
        ]
    }
    
    /// Generate a single synthetic event
    pub fn generate_event(&mut self, sequence: u64) -> SyntheticEvent {
        // Select country based on conflict intensity
        let country_weights: Vec<f64> = self.countries.iter()
            .map(|c| c.conflict_intensity)
            .collect();
        let country_dist = WeightedIndex::new(&country_weights).unwrap();
        let country = self.countries[country_dist.sample(&mut self.rng)].clone();
        
        // Select event type
        let type_weights: Vec<f64> = self.event_types.iter()
            .map(|t| t.weight)
            .collect();
        let type_dist = WeightedIndex::new(&type_weights).unwrap();
        let event_type = self.event_types[type_dist.sample(&mut self.rng)].clone();
        
        // Select subtype
        let subtype_weights: Vec<f64> = event_type.subtypes.iter()
            .map(|(_, w)| *w)
            .collect();
        let subtype_dist = WeightedIndex::new(&subtype_weights).unwrap();
        let sub_event_type = event_type.subtypes[subtype_dist.sample(&mut self.rng)].0.clone();
        
        // Generate location with realistic clustering
        let (lat, lon) = self.generate_location(&country);
        
        // Select actors
        let (actor1, actor2) = self.select_actors(&country, &event_type);
        
        // Generate fatalities based on event type with realistic distribution
        let fatalities = self.generate_fatalities(&event_type);
        
        // Generate date (weighted toward recent years)
        let year = self.generate_year();
        let date = self.generate_date_in_year(year);
        
        // Generate notes
        let notes = self.generate_notes(&actor1, &actor2, &event_type, fatalities);
        
        // Select province
        let province = country.provinces[self.rng.gen_range(0..country.provinces.len())].clone();
        
        SyntheticEvent {
            event_id: format!("{}-{}-{}", country.code, year, sequence),
            event_date: date.format("%Y-%m-%d").to_string(),
            year,
            event_type: event_type.name.clone(),
            sub_event_type,
            actor1,
            actor2,
            country: country.name.clone(),
            admin1: province.clone(),
            admin2: format!("District {}", self.rng.gen_range(1..20)),
            admin3: format!("Town {}", self.rng.gen_range(1..50)),
            latitude: lat,
            longitude: lon,
            notes,
            fatalities,
            source: "Synthetic generator".to_string(),
        }
    }
    
    fn generate_location(&mut self, country: &CountryProfile) -> (f64, f64) {
        // Generate clustered locations (conflicts tend to cluster)
        let angle: f64 = self.rng.gen_range(0.0..std::f64::consts::PI * 2.0);
        let distance: f64 = self.rng.gen_range(0.0..1.0f64).sqrt() * country.radius_km;
        
        // Convert to lat/lon (approximate)
        let lat_offset = distance * angle.cos() / 111.0; // 1 degree lat ≈ 111km
        let lon_offset = distance * angle.sin() / (111.0 * country.center_lat.to_radians().cos());
        
        let lat = country.center_lat + lat_offset;
        let lon = country.center_lon + lon_offset;
        
        (lat, lon)
    }
    
    fn select_actors(&mut self, country: &CountryProfile, event_type: &EventTypeProfile) -> (String, Option<String>) {
        let eligible_actors: Vec<&ActorProfile> = self.actors.iter()
            .filter(|a| a.countries.contains(&country.code) || a.countries.is_empty())
            .collect();
        
        if eligible_actors.is_empty() {
            return ("Unknown".to_string(), None);
        }
        
        let actor1 = eligible_actors[self.rng.gen_range(0..eligible_actors.len())].name.clone();
        
        // Some events have actor2
        let actor2 = if self.rng.gen_bool(0.6) {
            let actor2_candidates: Vec<&ActorProfile> = eligible_actors.iter()
                .filter(|a| a.name != actor1)
                .copied()
                .collect();
            
            if !actor2_candidates.is_empty() {
                Some(actor2_candidates[self.rng.gen_range(0..actor2_candidates.len())].name.clone())
            } else {
                None
            }
        } else {
            None
        };
        
        (actor1, actor2)
    }
    
    fn generate_fatalities(&mut self, event_type: &EventTypeProfile) -> u32 {
        // Use log-normal distribution for realistic fatality counts
        let mean = event_type.avg_fatalities.ln();
        let std_dev = (event_type.fatality_variance / event_type.avg_fatalities).sqrt();
        
        let log_normal: f64 = self.rng.gen::<f64>() * std_dev + mean;
        let fatalities = log_normal.exp().round() as u32;
        
        // Add occasional high-fatality events
        if self.rng.gen_bool(0.05) {
            fatalities * self.rng.gen_range(3..10)
        } else {
            fatalities
        }
    }
    
    fn generate_year(&mut self) -> i32 {
        // Weight toward recent years (2019-2024)
        let weights = vec![
            (2019, 0.15),
            (2020, 0.18),
            (2021, 0.20),
            (2022, 0.22),
            (2023, 0.25),
            (2024, 0.10),
        ];
        
        let year_weights: Vec<f64> = weights.iter().map(|(_, w)| *w).collect();
        let dist = WeightedIndex::new(&year_weights).unwrap();
        weights[dist.sample(&mut self.rng)].0
    }
    
    fn generate_date_in_year(&mut self, year: i32) -> DateTime<Utc> {
        let start_of_year = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let days_in_year = if year % 4 == 0 { 366 } else { 365 };
        let day_of_year = self.rng.gen_range(0..days_in_year);
        
        let date = start_of_year + Duration::days(day_of_year as i64);
        let hour = self.rng.gen_range(0..24);
        let minute = self.rng.gen_range(0..60);
        
        DateTime::from_naive_utc_and_offset(
            date.and_hms_opt(hour, minute, 0).unwrap(),
            Utc
        )
    }
    
    fn generate_notes(&mut self, actor1: &str, actor2: &Option<String>, event_type: &EventTypeProfile, fatalities: u32) -> String {
        let templates = vec![
            format!("{} engaged in {}.", actor1, event_type.name.to_lowercase()),
            format!("{} carried out {}.", actor1, event_type.name.to_lowercase()),
            format!("{} was involved in {}.", actor1, event_type.name.to_lowercase()),
        ];
        
        let mut note = templates[self.rng.gen_range(0..templates.len())].clone();
        
        if let Some(actor2) = actor2 {
            note.push_str(&format!(" Target: {}.", actor2));
        }
        
        if fatalities > 0 {
            note.push_str(&format!(" {} fatalities reported.", fatalities));
        }
        
        // Add occasional detail
        if self.rng.gen_bool(0.3) {
            let details = vec![
                "The attack occurred in the early morning.",
                "Civilian casualties were reported.",
                "Property damage was extensive.",
                "The incident triggered displacement.",
                "Local hospitals were overwhelmed.",
            ];
            note.push_str(" ");
            note.push_str(details[self.rng.gen_range(0..details.len())]);
        }
        
        note
    }
    
    /// Generate dataset and save to CSV
    pub fn generate_dataset(&mut self, count: usize, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("Generating {} synthetic events...", count);
        
        let mut events = Vec::with_capacity(count);
        for i in 0..count {
            events.push(self.generate_event(i as u64));
            
            if (i + 1) % 10000 == 0 {
                info!("Generated {} events...", i + 1);
            }
        }
        
        // Write to CSV
        let path = Path::new(output_path);
        let mut file = File::create(path)?;
        
        // CSV header
        writeln!(file, "event_id,event_date,year,event_type,sub_event_type,actor1,actor2,country,admin1,admin2,admin3,latitude,longitude,notes,fatalities,source")?;
        
        // Write events
        for event in &events {
            writeln!(file, "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                event.event_id,
                event.event_date,
                event.year,
                event.event_type,
                event.sub_event_type,
                event.actor1,
                event.actor2.as_deref().unwrap_or(""),
                event.country,
                event.admin1,
                event.admin2,
                event.admin3,
                event.latitude,
                event.longitude,
                event.notes.replace(",", ";"),
                event.fatalities,
                event.source
            )?;
        }
        
        info!("Dataset saved to {}", output_path);
        info!("Total events: {}", events.len());
        
        // Print statistics
        self.print_statistics(&events);
        
        Ok(())
    }
    
    fn print_statistics(&self, events: &[SyntheticEvent]) {
        let total_fatalities: u32 = events.iter().map(|e| e.fatalities).sum();
        let avg_fatalities = total_fatalities as f64 / events.len() as f64;
        
        info!("Statistics:");
        info!("  Total fatalities: {}", total_fatalities);
        info!("  Average fatalities per event: {:.2}", avg_fatalities);
        info!("  Countries covered: {}", self.countries.len());
        info!("  Event types: {}", self.event_types.len());
        
        // Event type distribution
        let mut type_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for event in events {
            *type_counts.entry(event.event_type.clone()).or_insert(0) += 1;
        }
        
        info!("  Event distribution:");
        for (event_type, count) in type_counts.iter().take(5) {
            let pct = (*count as f64 / events.len() as f64) * 100.0;
            info!("    {}: {} ({:.1}%)", event_type, count, pct);
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();
    
    info!("GHOST MIL-INT Synthetic Data Generator");
    info!("=====================================");
    
    // Default: Generate 100K events
    let count = std::env::var("EVENT_COUNT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(100_000);
    
    let output = std::env::var("OUTPUT")
        .unwrap_or_else(|_| "data/synthetic_acled.csv".to_string());
    
    let seed = std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);
    
    info!("Configuration:");
    info!("  Events: {}", count);
    info!("  Output: {}", output);
    info!("  Random seed: {}", seed);
    
    let mut generator = DataGenerator::new(seed);
    generator.generate_dataset(count, &output)?;
    
    info!("Generation complete!");
    
    Ok(())
}
