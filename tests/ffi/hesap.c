/* Ayrı derlenen C dosyası (extern object): yalnızca C tipleriyle çalışır. */
#include <stdint.h>
#include <math.h>

int64_t ffi_kare(int64_t x) { return x * x; }
double ffi_hipotenus(double a, double b) { return sqrt(a * a + b * b); }
#ifndef FFI_BAYRAK
#error "FFI_BAYRAK tanımlanmalı (extern object bayrakları)"
#endif
int64_t ffi_bayrak(void) { return FFI_BAYRAK; }
