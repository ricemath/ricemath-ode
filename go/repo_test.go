package ode

import (
 "os"
 "strings"
 "testing"
)

// Given the module file, when read, then it declares the public module path.
func TestModulePath(t *testing.T) {
 data, err := os.ReadFile("go.mod")
 if err != nil { t.Fatal(err) }
 if !strings.HasPrefix(string(data), "module ricemath.com/ode\n") {
  t.Fatalf("unexpected module path: %s", data)
 }
}
