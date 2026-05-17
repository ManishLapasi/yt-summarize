package main
 
import (
	"fmt"
	"os"
	"path/filepath"
)
 
// ── config defaults ───────────────────────────────────────────────────────────
 
const (
	maxTokens        = 16384 
	defaultMaxBudget = 1.00
 
	// Fallback pricing if not set in .env — conservative over-estimate
	defaultPriceInputPerM  = 3.00
	defaultPriceOutputPerM = 15.00
)
 
func main() {
	if len(os.Args) < 2 {
		fmt.Fprintln(os.Stderr, "Usage: ytsummarize <youtube-url-or-id>")
		fmt.Fprintln(os.Stderr, "Configure via .env — see .env.example")
		os.Exit(1)
	}

	mode := ModeMD
	if len(os.Args) >= 3 {
		switch os.Args[2] {
		case "md", "html", "all":
			mode = OutputMode(os.Args[2])
		default:
			fmt.Fprintf(os.Stderr, "Unknown mode %q — use md, html, or all\n", os.Args[2])
			os.Exit(1)
		}
	}

	if err := loadEnv(".env"); err != nil {
		fmt.Fprintf(os.Stderr, "Warning: %v\n", err)
	}
 
	cfg, err := loadConfig()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Config error: %v\n", err)
		os.Exit(1)
	}
	print(cfg.APIEndpoint)
	videoUrl := os.Args[1]
	videoID := extractVideoID(videoUrl)
	outDir := filepath.Join("/output", videoID)
 
	if err := os.MkdirAll(outDir, 0755); err != nil {
		fmt.Fprintf(os.Stderr, "mkdir: %v\n", err)
		os.Exit(1)
	}
	fmt.Printf("Output directory: %s\n", outDir)

	stats := &SessionStats{cfg: cfg}

	entries, fullText, err := fetchTranscript(videoUrl, outDir)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error while fetching transcript: %v\n", err)
		os.Exit(1)
	}
	fmt.Printf("  %d transcript entries fetched\n", len(entries))

	if err := budgetCheck(cfg, fullText); err != nil {
		fmt.Fprintf(os.Stderr, "\n%v\n", err)
		os.Exit(1)
	}

	videoPath, err := downloadVideo(videoUrl, outDir)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error while downloading video: %v\n", err)
		os.Exit(1)
	}

	summary, err := analyzeWithLLM(fullText, cfg, cfg.MaxMoments, stats)
	if err != nil {
		fmt.Fprintf(os.Stderr, "LLM error: %v\n", err)
		stats.print()
		os.Exit(1)
	}
	fmt.Printf("  %d key moments identified\n", len(summary.KeyMoments))
 
	if err := extractFrames(videoPath, outDir, summary.KeyMoments); err != nil {
		fmt.Fprintf(os.Stderr, "Frame extraction error: %v\n", err)
		os.Exit(1)
	}
 
	if err := writeOutput(summary, outDir, mode); err != nil {
		fmt.Fprintf(os.Stderr, "Markdown error: %v\n", err)
		os.Exit(1)
	}
 
	fmt.Printf("\n✓ Done! See %s/summary.md\n", outDir)
	stats.print()

}
