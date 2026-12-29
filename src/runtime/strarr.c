/* ===== alang çalışma zamanı ([str] gerektiren fonksiyonlar) ===== */
static T_As *al_s_split(AlStr *s, AlStr *sep) {
    T_As *r = NULL;
    if (sep->len == 0) al_panic("split: ayraç boş olamaz (karakterler için chars() kullanın)");
    int64_t start = 0, i = 0;
    while (i + sep->len <= s->len) {
        if (memcmp(s->data + i, sep->data, (size_t)sep->len) == 0) {
            al_As_push(&r, al_str_new(s->data + start, i - start));
            i += sep->len;
            start = i;
        } else {
            i++;
        }
    }
    al_As_push(&r, al_str_new(s->data + start, s->len - start));
    return r;
}
/* UTF-8 karakterlerine (kod noktalarına) böler. */
static T_As *al_s_chars(AlStr *s) {
    T_As *r = NULL;
    int64_t i = 0;
    while (i < s->len) {
        unsigned char c = (unsigned char)s->data[i];
        int64_t n = c < 0x80 ? 1 : (c >> 5) == 6 ? 2 : (c >> 4) == 14 ? 3 : (c >> 3) == 30 ? 4 : 1;
        if (i + n > s->len) n = s->len - i;
        al_As_push(&r, al_str_new(s->data + i, n));
        i += n;
    }
    return r;
}
static T_As *al_args(void) {
    T_As *r = NULL;
    for (int i = 1; i < al_argc; i++) al_As_push(&r, al_str_c(al_argv[i]));
    return r;
}
