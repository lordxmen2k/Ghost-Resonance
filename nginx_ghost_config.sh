#!/bin/bash
# Nginx config for GHOST MIL-INT on centroidai.dev with Let's Encrypt SSL

sudo tee /etc/nginx/sites-available/ghost-milint << 'EOF'
# HTTP - redirect all to HTTPS
server {
    listen 80;
    server_name centroidai.dev www.centroidai.dev ghost.centroidai.dev;
    return 301 https://centroidai.dev/ghost/;
}

# HTTPS - main site with ghost dashboard
server {
    listen 443 ssl http2;
    server_name centroidai.dev www.centroidai.dev;
    
    # Let's Encrypt SSL certificates
    ssl_certificate /etc/letsencrypt/live/centroidai.dev/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/centroidai.dev/privkey.pem;
    
    # SSL security settings
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_prefer_server_ciphers on;
    ssl_ciphers ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256:ECDHE-ECDSA-AES256-GCM-SHA384:ECDHE-RSA-AES256-GCM-SHA384;
    
    # GHOST Dashboard proxy
    location /ghost/ {
        proxy_pass http://127.0.0.1:9090/;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-Host $host;
        proxy_set_header X-Forwarded-Prefix /ghost;
        
        # Timeouts for WebSocket
        proxy_read_timeout 86400;
        proxy_send_timeout 86400;
    }
    
    # Redirect root to /ghost/
    location = / {
        return 301 /ghost/;
    }
    
    # (Optional) Keep your existing site config here
    # location / { ... }
}

# Redirect ghost subdomain to main domain
server {
    listen 443 ssl http2;
    server_name ghost.centroidai.dev;
    
    ssl_certificate /etc/letsencrypt/live/centroidai.dev/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/centroidai.dev/privkey.pem;
    
    return 301 https://centroidai.dev/ghost/;
}
EOF

# Test and reload
echo "Testing Nginx config..."
sudo nginx -t

if [ $? -eq 0 ]; then
    echo "Config OK. Reloading Nginx..."
    sudo systemctl reload nginx
    echo "Done! Access: https://centroidai.dev/ghost/"
else
    echo "Config test failed!"
fi
