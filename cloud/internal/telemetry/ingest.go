// Package telemetry defines the ingestion contract for endpoint signals.
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
package telemetry

// Event is a normalized telemetry record from an endpoint.
type Event struct {
	EndpointID string `json:"endpoint_id"`
	Kind       string `json:"kind"`
	Payload    []byte `json:"payload"`
}

// Sink accepts events for storage and correlation.
type Sink interface {
	Accept(Event) error
}

// MemorySink is a minimal in-memory implementation for skeleton testing.
type MemorySink struct {
	events []Event
}

// Accept stores an event in memory.
func (m *MemorySink) Accept(e Event) error {
	m.events = append(m.events, e)
	return nil
}

// Count returns the number of accepted events.
func (m *MemorySink) Count() int {
	return len(m.events)
}
