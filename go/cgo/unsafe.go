//go:build cgo

package odecgo

// This file holds every use of package unsafe for the cgo glue. It does not
// import "C", so cgo does not add a second (blank) import of unsafe here.

import "unsafe"

// ptr is the untyped pointer that the C glue passes to and from Go.
type ptr = unsafe.Pointer

// first returns the address of the first element of s, or of a new zero
// value when s is empty, because the C ABI requires a non-null pointer.
func first[T any](s []T) *T {
	if len(s) == 0 {
		return new(T)
	}
	return &s[0]
}

// pointer supplies the non-null empty-slice pointer required by the C ABI.
func pointer[T any](s []T) ptr { return ptr(first(s)) }

// addr converts a typed pointer from C into an untyped pointer.
func addr[T any](p *T) ptr { return ptr(p) }

// cast converts an untyped pointer from C into a typed pointer.
func cast[T any](p ptr) *T { return (*T)(p) }

// slice views n elements of type T at p without a copy.
func slice[T any](p ptr, n int) []T { return unsafe.Slice((*T)(p), n) }

// isSingle reports whether T has the size of a float32.
func isSingle[T any]() bool {
	var zero T
	return unsafe.Sizeof(zero) == 4
}
