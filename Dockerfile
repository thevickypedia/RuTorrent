FROM rust:1.95-bookworm AS builder
WORKDIR /usr/src/rutorrent

COPY . .
RUN cargo install --path .

FROM debian:bookworm-slim

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
      ca-certificates \
      openssh-client \
      rsync && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/local/cargo/bin/rutorrent /usr/local/bin/rutorrent

RUN mkdir -p /root/.ssh && \
    chmod 700 /root/.ssh

CMD ["rutorrent"]
