// Command valkyrie-api is the cloud control-plane skeleton.
//
// It currently exposes only a health endpoint. Intelligence, telemetry
// ingestion and rule distribution are added in later phases.
//
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
package main

import (
	"encoding/json"
	"log"
	"net/http"
)

func healthHandler(w http.ResponseWriter, _ *http.Request) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(map[string]string{
		"status":  "ok",
		"service": "valkyrie-api",
	})
}

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("/healthz", healthHandler)

	log.Println("valkyrie-api listening on :8080")
	if err := http.ListenAndServe(":8080", mux); err != nil {
		log.Fatal(err)
	}
}
