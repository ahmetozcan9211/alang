// std/process: başka programları çalıştırma, ortam değişkenleri, bekleme.
//
//     import "std/process";

extern include "handles.c";
extern include "os.c";

extern fn al_sys_proc_run(program: str, args: [str], input: str) -> Result<int, str>;
extern fn al_sys_proc_code(h: int) -> int;
extern fn al_sys_proc_stdout(h: int) -> str;
extern fn al_sys_proc_stderr(h: int) -> str;
extern fn al_sys_proc_free(h: int);
extern fn al_sys_env_get(name: str) -> Result<str, str>;
extern fn al_sys_sleep_ms(ms: int);

// Biten sürecin çıkış kodu, standart çıktısı ve hata çıktısı.
pub struct ProcessOutput {
    // çıkış kodu (sinyalle sonlandıysa 128 + sinyal)
    pub code: int,
    pub stdout: str,
    pub stderr: str,
}

impl ProcessOutput {
    pub fn success(self) -> bool {
        return self.code == 0;
    }
}

// Programı çalıştırır ve bitmesini bekler. Program PATH'te aranır; kabuk kullanılmaz,
// bu yüzden argümanlar olduğu gibi iletilir.
pub fn run_process(program: str, args: [str]) -> Result<ProcessOutput, str> {
    return run_process_input(program, args, "");
}

// Programın standart girdisine input yazılır.
pub fn run_process_input(program: str, args: [str], input: str) -> Result<ProcessOutput, str> {
    let h = al_sys_proc_run(program, args, input)?;
    let out = ProcessOutput { code: al_sys_proc_code(h), stdout: al_sys_proc_stdout(h), stderr: al_sys_proc_stderr(h) };
    al_sys_proc_free(h);
    return Ok(out);
}

// Ortam değişkeni; tanımlı değilse None.
pub fn env_var(name: str) -> Option<str> {
    return al_sys_env_get(name).ok();
}

// Programı ms milisaniye bekletir.
pub fn sleep_ms(ms: int) {
    al_sys_sleep_ms(ms);
}
