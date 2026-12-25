#!/bin/bash

# Load .env into exported environment variables
set -a        # auto-export all subsequent assignments
source .env   # read key=value pairs from file
set +a        # disable auto-export

DEFAULT_USERNAME="admin"
DEFAULT_PASSWORD=$(openssl rand -base64 32 | tr -dc 'A-Za-z0-9' | head -c 16)

username="${QBIT_USERNAME:-${DEFAULT_USERNAME}}"
password="${QBIT_PASSWORD:-${DEFAULT_PASSWORD}}"
apikey="${QBIT_APIKEY}"
server_domains="${QBIT_SERVER_DOMAINS:-*}"

if [ "$password" == "$DEFAULT_PASSWORD" ]; then
  echo "Generated password: ${password}"
  printf "\nQBIT_USERNAME=%s\nQBIT_PASSWORD=%s\n" "$username" "$password" >> .env
fi

# Generate 16 random bytes
salt_raw=$(openssl rand 16)

# Base64 encode salt (without line breaks)
salt_b64=$(printf '%s' "$salt_raw" | base64 -w 0)

# Convert salt to hex for OpenSSL
salt_hex=$(printf '%s' "$salt_raw" | xxd -p -c 256)

# Derive 64-byte PBKDF2-HMAC-SHA512 key
key_hex=$(openssl kdf \
    -keylen 64 \
    -kdfopt digest:SHA512 \
    -kdfopt hexpass:$(printf '%s' "$password" | xxd -p -c 256) \
    -kdfopt hexsalt:"$salt_hex" \
    -kdfopt iter:100000 \
    PBKDF2)

# Base64 encode derived key
key_b64=$(printf '%s' "$key_hex" | xxd -r -p | base64 -w 0)

cat > qbit.conf <<EOF
[BitTorrent]
Session\DefaultSavePath=/downloads/
Session\TempPath=/downloads/incomplete/
Session\TempPathEnabled=true

[Preferences]
WebUI\ServerDomains=${server_domains}
WebUI\Username=${username}
WebUI\Password_PBKDF2="@ByteArray(${salt_b64}:${key_b64})"
WebUI\APIKey=${apikey}
EOF

# Build from local repo
docker build -t thevickypedia/rutorrent .

# Run the entire stack (qBit + rutorrent + tor)
docker-compose up -d
