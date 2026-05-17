# ── stage 1: build the Go binary ─────────────────────────────────────────────
FROM golang:1.25-alpine AS builder

WORKDIR /src
COPY go.mod *.go ./
RUN go build -o ytsummarize .

# ── stage 2: runtime ──────────────────────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ffmpeg \
    ca-certificates \
    curl \
    python3 \
 && rm -rf /var/lib/apt/lists/*

RUN curl -L https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp -o /usr/local/bin/yt-dlp \
 && chmod +x /usr/local/bin/yt-dlp

COPY --from=builder /src/ytsummarize /usr/local/bin/ytsummarize

WORKDIR /app

VOLUME ["/output"]

ENTRYPOINT ["ytsummarize"]
