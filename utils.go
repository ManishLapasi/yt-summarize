package main

import (
	"os/exec"
	"fmt"
	"bytes"
	"strings"
	"regexp"
	"os"
	"path/filepath"
)

type OutputMode string
 
const (
	ModeMD   OutputMode = "md"
	ModeHTML OutputMode = "html"
	ModeAll  OutputMode = "all"
)

func extractVideoID(url string) string {
	re := regexp.MustCompile(`(?:v=|youtu\.be/|embed/)([a-zA-Z0-9_-]{11})`)
	if m := re.FindStringSubmatch(url); len(m) > 1 {
		return m[1]
	}
	return url
}

func run(name string, args ...string) (string, error) {
	cmd := exec.Command(name, args...)
	var out, errBuf bytes.Buffer
	cmd.Stdout = &out
	cmd.Stderr = &errBuf
	if err := cmd.Run(); err != nil {
		return "", fmt.Errorf("%s: %w\n%s", name, err, errBuf.String())
	}
	return out.String(), nil
}

func sanitize(s string) string {
	re := regexp.MustCompile(`[^a-zA-Z0-9]+`)
	return strings.Trim(re.ReplaceAllString(s, "_"), "_")
}

func buildHTML(summary *Summary) string {
	var sb strings.Builder
	sb.WriteString(`<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>`)
	sb.WriteString(summary.Title)
	sb.WriteString(`</title>
<style>
  body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
         max-width: 860px; margin: 0 auto; padding: 2rem; color: #1a1a1a; }
  h1   { font-size: 1.8rem; margin-bottom: 0.25rem; }
  h2   { font-size: 1.2rem; margin-top: 2rem; border-bottom: 1px solid #e5e5e5;
         padding-bottom: 0.4rem; }
  h3   { font-size: 1rem; margin-top: 1.5rem; color: #333; }
  .tldr { background: #f5f5f5; border-left: 4px solid #555; padding: 0.8rem 1rem;
          border-radius: 4px; margin: 1rem 0; }
  .moment { margin-bottom: 2rem; }
  .moment img { width: 100%; max-width: 720px; border-radius: 6px;
                margin: 0.5rem 0; display: block; }
  .timestamp { font-family: monospace; font-size: 0.85rem; color: #666;
               background: #f0f0f0; padding: 2px 6px; border-radius: 3px; }
  .takeaways ul { padding-left: 1.2rem; }
  .takeaways li { margin-bottom: 0.4rem; }
</style>
</head>
<body>
`)
	sb.WriteString(fmt.Sprintf("<h1>%s</h1>\n", summary.Title))
	sb.WriteString(fmt.Sprintf(`<div class="tldr"><p>%s</p></div>`+"\n", summary.TLDr))
 
	sb.WriteString("<h2>Key Moments</h2>\n")
	for i, m := range summary.KeyMoments {
		frameFile := fmt.Sprintf("frames/%02d_%s.jpg", i+1, sanitize(m.Title))
		sb.WriteString(`<div class="moment">` + "\n")
		sb.WriteString(fmt.Sprintf(`  <h3>%d. %s <span class="timestamp">%d:%02d</span></h3>`+"\n",
			i+1, m.Title, int(m.Timestamp)/60, int(m.Timestamp)%60))
		sb.WriteString(fmt.Sprintf(`  <img src="%s" alt="%s">`+"\n", frameFile, m.Title))
		sb.WriteString(fmt.Sprintf("  <p>%s</p>\n", m.Description))
		sb.WriteString("</div>\n")
	}
 
	sb.WriteString(`<div class="takeaways"><h2>Key Takeaways</h2><ul>` + "\n")
	for _, t := range summary.Takeaways {
		sb.WriteString(fmt.Sprintf("  <li>%s</li>\n", t))
	}
	sb.WriteString("</ul></div>\n")
	sb.WriteString("</body>\n</html>\n")
	return sb.String()
}

func buildMarkdown(summary *Summary) string {
	fmt.Println("→ Writing markdown...")
	var sb strings.Builder
 
	sb.WriteString(fmt.Sprintf("# %s\n\n", summary.Title))
	sb.WriteString(fmt.Sprintf("## TL;DR\n\n%s\n\n", summary.TLDr))
	sb.WriteString("## Key Moments\n\n")
	for i, m := range summary.KeyMoments {
		frameFile := fmt.Sprintf("frames/%02d_%s.jpg", i+1, sanitize(m.Title))
		sb.WriteString(fmt.Sprintf("### %d. %s (`%d:%02d`)\n\n",
			i+1, m.Title, int(m.Timestamp)/60, int(m.Timestamp)%60))
		sb.WriteString(fmt.Sprintf("![%s](%s)\n\n", m.Title, frameFile))
		sb.WriteString(fmt.Sprintf("%s\n\n", m.Description))
	}
	sb.WriteString("## Key Takeaways\n\n")
	for _, t := range summary.Takeaways {
		sb.WriteString(fmt.Sprintf("- %s\n", t))
	}
 
	return sb.String() 
}


func writeOutput(summary *Summary, outDir string, mode OutputMode) error {
	switch mode {
	case ModeMD:
		fmt.Println("→ Writing markdown...")
		return os.WriteFile(filepath.Join(outDir, "summary.md"), []byte(buildMarkdown(summary)), 0644)
	case ModeHTML:
		fmt.Println("→ Writing HTML...")
		return os.WriteFile(filepath.Join(outDir, "summary.html"), []byte(buildHTML(summary)), 0644)
	case ModeAll:
		fmt.Println("→ Writing markdown and HTML...")
		if err := os.WriteFile(filepath.Join(outDir, "summary.md"), []byte(buildMarkdown(summary)), 0644); err != nil {
			return err
		}
		return os.WriteFile(filepath.Join(outDir, "summary.html"), []byte(buildHTML(summary)), 0644)
	default:
		return fmt.Errorf("unknown output mode %q — use md, html, or all", mode)
	}
}
