/* Üretilen koda eklenen C dosyası (extern include): alang'ın çalışma zamanı
   yardımcılarını (AlStr, al_str_c, AlBuf...) kullanabilir. */
static AlStr *ffi_selam(AlStr *ad) {
    AlBuf b = {0};
    al_buf_cstr(&b, "merhaba, ");
    al_buf_str(&b, ad);
    return al_buf_finish(&b);
}
static bool ffi_bol(int64_t a, int64_t b, int64_t *out, AlStr **err) {
    if (b == 0) { *err = al_str_c("sıfıra bölünemez"); return false; }
    *out = a / b;
    return true;
}
static int64_t ffi_toplam(T_As *xs) {
    int64_t n = 0;
    for (int64_t i = 0; xs && i < xs->len; i++) n += xs->data[i]->len;
    return n;
}
static bool ffi_pozitif(double x) { return x > 0; }
static void ffi_yaz(AlStr *s) { fwrite(s->data, 1, (size_t)s->len, stdout); fputc('\n', stdout); }
static uint8_t ffi_ters_bayt(uint8_t x) { return (uint8_t)~x; }
static uint64_t ffi_buyuk(int32_t x) { return (uint64_t)x * 4000000000ULL; }
