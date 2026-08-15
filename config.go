package main

import (
	"fmt"
	"os"
	"strconv"
	"bufio"
	"strings"
)

type Config struct {
	APIKey        string
	APIEndpoint   string
	Model         string
	MaxMoments    int
	MaxBudget     float64
	PriceInputPerM  float64
	PriceOutputPerM float64
}

func loadConfig() (*Config, error) {
	cfg := &Config{}
 
	cfg.APIKey = os.Getenv("MODEL_API_KEY")
	if cfg.APIKey == "" {
		return nil, fmt.Errorf("MODEL_API_KEY not set (add it to .env)")
	}
 
	cfg.APIEndpoint = os.Getenv("MODEL_API_ENDPOINT")
	if cfg.APIEndpoint == "" {
		return nil, fmt.Errorf("MODEL_API_ENDPOINT not set (add it to .env)")
	}
 
	cfg.Model = os.Getenv("MODEL")
	if cfg.Model == "" {
		return nil, fmt.Errorf("MODEL not set (add it to .env)")
	}
 
	cfg.MaxMoments = 15
	if v := os.Getenv("MAX_MOMENTS"); v != "" {
		if n, err := strconv.Atoi(v); err == nil && n > 0 {
			cfg.MaxMoments = n
		}
	}
 
	cfg.MaxBudget = defaultMaxBudget
	if v := os.Getenv("MAX_BUDGET_USD"); v != "" {
		if f, err := strconv.ParseFloat(v, 64); err == nil && f > 0 {
			cfg.MaxBudget = f
		}
	}
 
	cfg.PriceInputPerM = defaultPriceInputPerM
	if v := os.Getenv("PRICE_INPUT_PER_M"); v != "" {
		if f, err := strconv.ParseFloat(v, 64); err == nil && f >= 0 {
			cfg.PriceInputPerM = f
		}
	}
 
	cfg.PriceOutputPerM = defaultPriceOutputPerM
	if v := os.Getenv("PRICE_OUTPUT_PER_M"); v != "" {
		if f, err := strconv.ParseFloat(v, 64); err == nil && f >= 0 {
			cfg.PriceOutputPerM = f
		}
	}
 
	return cfg, nil
}

func loadEnv(path string) error {
	f, err := os.Open(path)
	if err != nil {
		if os.IsNotExist(err) {
			return nil
		}
		return fmt.Errorf("open .env: %w", err)
	}
	defer f.Close()
 
	scanner := bufio.NewScanner(f)
	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		parts := strings.SplitN(line, "=", 2)
		if len(parts) != 2 {
			continue
		}
		key := strings.TrimSpace(parts[0])
		val := strings.Trim(strings.TrimSpace(parts[1]), `"'`)
		if os.Getenv(key) == "" {
			os.Setenv(key, val)
		}
	}
	return scanner.Err()
}
