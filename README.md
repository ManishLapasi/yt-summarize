# yt-summarize

Downloads a YouTube video, extracts the transcript, asks an LLM to identify key moments, grabs the corresponding frames with ffmpeg, and writes a markdown summary with embedded screenshots.

## Requirements

- Docker
- An API key for any OpenAI-compatible LLM endpoint (Anthropic, OpenAI, Gemini, Groq, Ollama, etc.)

## Setup

```bash
cp .env.example .env
# edit .env with your endpoint, key, and model
```

## Usage

```bash
# build once
docker build -t yt-summarize .

# run
docker run --rm \
  -v $(pwd)/.env:/app/.env \
  -v /your/local/dir:/output \
  yt-summarize "https://www.youtube.com/watch?v=dQw4w9WgXcQ" all
```

Files land in `/your/local/dir/<video_id>/`.

## Output

```
<video_id>/
  summary.md        ← markdown with embedded frame references
  summary.html      ← html with embedded frame references
  video.mp4         ← downloaded video (delete after to save space)
  frames/
    01_Introduction.jpg
    02_Key_Demo.jpg
    ...
```

## What it does

1. **Transcript** — `yt-dlp` pulls auto-generated captions (json3) with millisecond timestamps
2. **Budget check** — estimates token cost from transcript length, hard-stops if over ceiling, asks for confirmation before proceeding
3. **Download** — `yt-dlp` downloads the video at 720p
4. **Analysis** — sends the timestamped transcript to the LLM, gets back JSON: title, TL;DR, up to `MAX_MOMENTS` key moments, and takeaways
5. **Frames** — `ffmpeg -ss <timestamp> -i video.mp4 -vframes 1` grabs a JPEG at each moment
6. **Markdown** — assembles everything into `summary.md` with frames referenced inline
7. **Session stats** — prints actual token usage and cost after each run

## Configuration

All config lives in `.env`. See `.env.example` for the full reference. Key variables:

| Variable | Required | Default | Description |
|---|---|---|---|
| `MODEL_API_ENDPOINT` | ✓ | — | OpenAI-compatible chat completions URL |
| `MODEL_API_KEY` | ✓ | — | API key for the endpoint |
| `MODEL` | ✓ | — | Model string (e.g. `gemini-2.5-flash`) |
| `MAX_MOMENTS` | | `15` | Max key moments to extract |
| `MAX_BUDGET_USD` | | `1.00` | Hard budget ceiling in USD |
| `PRICE_INPUT_PER_M` | | `3.00` | Input token price per million (for cost estimates) |
| `PRICE_OUTPUT_PER_M` | | `15.00` | Output token price per million (for cost estimates) |

## Supported endpoints

Any OpenAI-compatible `/v1/chat/completions` endpoint works. Examples:

| Provider | Endpoint | Free tier? |
|---|---|---|
| Gemini | `https://generativelanguage.googleapis.com/v1beta/openai/chat/completions` | Yes (rate limited) |
| OpenAI | `https://api.openai.com/v1/chat/completions` | No |
| Groq | `https://api.groq.com/openai/v1/chat/completions` | Yes |
| Ollama | `http://localhost:11434/v1/chat/completions` | Yes (local) |
| OpenRouter | `https://openrouter.ai/api/v1/chat/completions` | Some models |

## Project structure

```
.
├── main.go       # pipeline: transcript → download → analyze → frames → markdown
├── config.go     # Config struct, loadEnv(), loadConfig()
├── llm.go        # LLM helpers - TranscriptEntry, ChatRequest/Response, KeyMoment, Summary, SessonStats
├── utils.go      # Common helpers - run commands, save outputs 
├── yt.go         # Youtube helpers - get transcripts/video
├── go.mod
├── Dockerfile
```

## Notes

- Videos without captions will fail at the transcript step. A Whisper fallback is planned.
- Set `PRICE_INPUT_PER_M=0` and `PRICE_OUTPUT_PER_M=0` for free/local models to suppress cost output.
- The video file is kept after the run — delete `video.mp4` manually if disk space is a concern.
