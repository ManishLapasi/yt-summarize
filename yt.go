package main

import (
	"fmt"
	"path/filepath"
	"os"
	"strings"
	"encoding/json"
	"strconv"
)

type TranscriptEntry struct {
	Text  string  `json:"text"`
	Start float64 `json:"start"`
	Dur   float64 `json:"duration"`
}

type KeyMoment struct {
	Timestamp   float64 `json:"timestamp"`
	Title       string  `json:"title"`
	Description string  `json:"description"`
}

type Summary struct {
	Title      string      `json:"title"`
	TLDr       string      `json:"tldr"`
	KeyMoments []KeyMoment `json:"key_moments"`
	Takeaways  []string    `json:"takeaways"`
}

func fetchTranscript(videoURL, outDir string) ([]TranscriptEntry, string, error) {
	fmt.Println("→ Fetching transcript...")
 
	_, err := run("yt-dlp",
		"--write-auto-sub", "--sub-lang", "en", "--sub-format", "json3",
		"--skip-download", "--no-playlist",
		"-o", filepath.Join(outDir, "sub"),
		videoURL,
	)
	if err != nil {
		return nil, "", fmt.Errorf("yt-dlp transcript: %w", err)
	}
 
	matches, _ := filepath.Glob(filepath.Join(outDir, "sub*.json3"))
	if len(matches) == 0 {
		return nil, "", fmt.Errorf("no subtitle file found (video may not have captions)")
	}
	subFile := matches[0]
	defer os.Remove(subFile)
 
	data, err := os.ReadFile(subFile)
	if err != nil {
		return nil, "", err
	}
 
	var raw struct {
		Events []struct {
			TStartMs    float64 `json:"tStartMs"`
			DDurationMs float64 `json:"dDurationMs"`
			Segs        []struct {
				Utf8 string `json:"utf8"`
			} `json:"segs"`
		} `json:"events"`
	}
	if err := json.Unmarshal(data, &raw); err != nil {
		return nil, "", fmt.Errorf("parse subtitles: %w", err)
	}
 
	var entries []TranscriptEntry
	var fullText strings.Builder
	for _, ev := range raw.Events {
		var text strings.Builder
		for _, seg := range ev.Segs {
			text.WriteString(seg.Utf8)
		}
		t := strings.TrimSpace(text.String())
		if t == "" || t == "\n" {
			continue
		}
		entry := TranscriptEntry{Text: t, Start: ev.TStartMs / 1000, Dur: ev.DDurationMs / 1000}
		entries = append(entries, entry)
		fmt.Fprintf(&fullText, "[%.1fs] %s\n", entry.Start, entry.Text)
	}
 
	return entries, fullText.String(), nil
}

func downloadVideo(videoURL, outDir string) (string, error) {
	fmt.Println("→ Downloading video (720p)...")
	videoPath := filepath.Join(outDir, "video.mp4")
	_, err := run("yt-dlp",
		"-f", "bestvideo[height<=720][ext=mp4]+bestaudio[ext=m4a]/best[height<=720][ext=mp4]/best[height<=720]",
		"--merge-output-format", "mp4", "--no-playlist",
		"-o", videoPath, videoURL,
	)
	if err != nil {
		return "", fmt.Errorf("yt-dlp download: %w", err)
	}
	return videoPath, nil
}

func extractFrames(videoPath, outDir string, moments []KeyMoment) error {
	fmt.Printf("→ Extracting %d keyframes...\n", len(moments))
	framesDir := filepath.Join(outDir, "frames")
	os.MkdirAll(framesDir, 0755)
 
	for i, m := range moments {
		outPath := filepath.Join(framesDir, fmt.Sprintf("%02d_%s.jpg", i+1, sanitize(m.Title)))
		ts := strconv.FormatFloat(m.Timestamp, 'f', 2, 64)
		_, err := run("ffmpeg", "-ss", ts, "-i", videoPath, "-vframes", "1", "-q:v", "2", "-y", outPath)
		if err != nil {
			fmt.Printf("  ⚠ frame %d failed: %v\n", i+1, err)
			continue
		}
		fmt.Printf("  ✓ frame %02d @ %ss → %s\n", i+1, ts, filepath.Base(outPath))
	}
	return nil
}
