// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
package telemetry

import "testing"

func TestMemorySink(t *testing.T) {
	s := &MemorySink{}
	if err := s.Accept(Event{EndpointID: "e1", Kind: "finding"}); err != nil {
		t.Fatal(err)
	}
	if s.Count() != 1 {
		t.Fatalf("want 1, got %d", s.Count())
	}
}
