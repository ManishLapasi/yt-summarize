package main

import (
	"fmt"
	"encoding/json"
	"bufio"
	"strings"
	"os"
	"net/http"
	"bytes"
	"io"
)

type SessionStats struct {
	InputTokens  int
	OutputTokens int
	cfg          *Config
}
 
func (s *SessionStats) add(input, output int) {
	s.InputTokens += input
	s.OutputTokens += output
}
 
func (s *SessionStats) cost() float64 {
	return (float64(s.InputTokens)/1_000_000)*s.cfg.PriceInputPerM +
		(float64(s.OutputTokens)/1_000_000)*s.cfg.PriceOutputPerM
}
 
func (s *SessionStats) print() {
	fmt.Println()
	fmt.Println("─────────────────────────────────────")
	fmt.Println("  Session stats")
	fmt.Println("─────────────────────────────────────")
	fmt.Printf("  Model         : %s\n", s.cfg.Model)
	fmt.Printf("  Endpoint      : %s\n", s.cfg.APIEndpoint)
	fmt.Printf("  Input tokens  : %d\n", s.InputTokens)
	fmt.Printf("  Output tokens : %d\n", s.OutputTokens)
	fmt.Printf("  Total tokens  : %d\n", s.InputTokens+s.OutputTokens)
	if s.cfg.PriceInputPerM > 0 || s.cfg.PriceOutputPerM > 0 {
		fmt.Printf("  Actual cost   : $%.4f\n", s.cost())
	} else {
		fmt.Println("  Actual cost   : (pricing not set)")
	}
	fmt.Println("─────────────────────────────────────")
}
 
func estimateTokens(text string) int { return len(text) / 4 }
 
func (cfg *Config) estimateCost(inputTokens, outputTokens int) float64 {
	return (float64(inputTokens)/1_000_000)*cfg.PriceInputPerM +
		(float64(outputTokens)/1_000_000)*cfg.PriceOutputPerM
}
 
func budgetCheck(cfg *Config, promptText string) error {
	inputEst := estimateTokens(promptText)
	outputEst := maxTokens
	est := cfg.estimateCost(inputEst, outputEst)
 
	fmt.Println()
	fmt.Println("─────────────────────────────────────")
	fmt.Println("  Pre-run cost estimate")
	fmt.Println("─────────────────────────────────────")
	fmt.Printf("  Model              : %s\n", cfg.Model)
	fmt.Printf("  Endpoint           : %s\n", cfg.APIEndpoint)
	fmt.Printf("  Input tokens  (est): %d\n", inputEst)
	fmt.Printf("  Output tokens (max): %d\n", outputEst)
	fmt.Printf("  Price in / out /M  : $%.2f / $%.2f\n", cfg.PriceInputPerM, cfg.PriceOutputPerM)
	fmt.Printf("  Estimated cost     : $%.4f\n", est)
	fmt.Printf("  Budget ceiling     : $%.4f\n", cfg.MaxBudget)
	fmt.Println("─────────────────────────────────────")
 
	if est > cfg.MaxBudget {
		return fmt.Errorf(
			"estimated cost $%.4f exceeds budget ceiling $%.4f — raise MAX_BUDGET_USD in .env",
			est, cfg.MaxBudget,
		)
	}
 
	fmt.Print("\n  Proceed? [y/N] ")
	scanner := bufio.NewScanner(os.Stdin)
	scanner.Scan()
	if answer := strings.ToLower(strings.TrimSpace(scanner.Text())); answer != "y" && answer != "yes" {
		return fmt.Errorf("aborted by user")
	}
	fmt.Println()
	return nil
}
type ChatRequest struct {
	Model     string        `json:"model"`
	MaxTokens int           `json:"max_tokens"`
	Messages  []ChatMessage `json:"messages"`
}
 
type ChatMessage struct {
	Role    string `json:"role"`
	Content string `json:"content"`
}
 
type ChatResponse struct {
	Choices []struct {
		Message struct {
			Content string `json:"content"`
		} `json:"message"`
	} `json:"choices"`
	Usage struct {
		PromptTokens     int `json:"prompt_tokens"`
		CompletionTokens int `json:"completion_tokens"`
	} `json:"usage"`
}

func analyzeWithLLM(transcript string, cfg *Config, maxMoments int, stats *SessionStats) (*Summary, error) {
	fmt.Printf("→ Analyzing transcript (%s @ %s)...\n", cfg.Model, cfg.APIEndpoint)
 
	prompt := fmt.Sprintf(`You are analyzing a YouTube video transcript. Extract the most important moments and summarize the video.
 
TRANSCRIPT (format: [timestamp_seconds] text):
%s
 
Respond with ONLY valid JSON matching this exact structure:
{
  "title": "concise video title",
  "tldr": "2-3 sentence summary of the whole video",
  "key_moments": [
    {
      "timestamp": 42.5,
      "title": "Short label for this moment",
      "description": "What happens / why it matters (1-2 sentences)"
    }
  ],
  "takeaways": ["key insight 1", "key insight 2", "key insight 3"]
}
 
Rules:
- Pick up to %d key moments. Include as many as are genuinely meaningful — do not pad with filler, but do not artificially cap either.
- timestamp must be the exact float from the transcript (seconds)
- takeaways should be actionable or memorable insights
- No markdown, no code fences, raw JSON only`, transcript, maxMoments)
 
	reqBody, _ := json.Marshal(ChatRequest{
		Model:     cfg.Model,
		MaxTokens: maxTokens,
		Messages:  []ChatMessage{{Role: "user", Content: prompt}},
	})
 
	req, err := http.NewRequest("POST", cfg.APIEndpoint, bytes.NewReader(reqBody))
	if err != nil {
		return nil, err
	}
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Authorization", "Bearer "+cfg.APIKey)
 
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("API request: %w", err)
	}
	defer resp.Body.Close()
 
	body, _ := io.ReadAll(resp.Body)
	if resp.StatusCode != 200 {
		return nil, fmt.Errorf("API error %d: %s", resp.StatusCode, body)
	}
 
	var cr ChatResponse
	if err := json.Unmarshal(body, &cr); err != nil {
		return nil, fmt.Errorf("parse response: %w", err)
	}
	if len(cr.Choices) == 0 {
		return nil, fmt.Errorf("empty response from API")
	}
 
	stats.add(cr.Usage.PromptTokens, cr.Usage.CompletionTokens)
	fmt.Printf("  tokens used: %d in / %d out  ($%.4f)\n",
		cr.Usage.PromptTokens, cr.Usage.CompletionTokens,
		cfg.estimateCost(cr.Usage.PromptTokens, cr.Usage.CompletionTokens))
 
	var summary Summary
	if err := json.Unmarshal([]byte(strings.TrimSpace(cr.Choices[0].Message.Content)), &summary); err != nil {
		return nil, fmt.Errorf("parse summary JSON: %w\nRaw: %s", err, cr.Choices[0].Message.Content)
	}
	return &summary, nil
}
