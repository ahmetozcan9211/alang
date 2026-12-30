// std/process ve std/fs (Unix komutlarıyla; Windows'ta çalıştırılmaz).
import "std/process";
import "std/fs";

fn main() {
    let p = run_process("echo", ["a  b", "c"]).unwrap();
    write(p.stdout);
    print(p.success());
    let q = run_process_input("cat", [], "girdi\nsatırları").unwrap();
    print(q.stdout);
    let r = run_process("sh", ["-c", "echo hata >&2; exit 3"]).unwrap();
    print("{r.code} {r.stderr.trim()} {r.success()}");
    print(run_process("boyle-bir-program-yok", []).unwrap_err());
    print(env_var("ALANG_TEST_DEGISKENI").unwrap_or("tanımsız"));
    print(env_var("ALANG_YOK_BOYLE_BIR_SEY").is_none());

    let kok = "surec_test_klasoru";
    let d = join_path(kok, "alt/derin");
    create_dir(d).unwrap();
    create_dir(d).unwrap();
    let f = join_path(d, "a.txt");
    write_file(f, "bir").unwrap();
    print(append_file(f, "+iki").unwrap());
    print(read_file(f).unwrap());
    write_file(join_path(d, "b.txt"), "").unwrap();
    print(list_dir(d).unwrap());
    print("{path_exists(f)} {is_dir(f)} {is_dir(d)}");
    print(remove_path(kok).is_err());
    remove_path(f).unwrap();
    remove_path(join_path(d, "b.txt")).unwrap();
    remove_path(d).unwrap();
    remove_path(join_path(kok, "alt")).unwrap();
    remove_path(kok).unwrap();
    print(path_exists(kok));
    print(list_dir(kok).is_err());
    let t0 = clock_ms();
    sleep_ms(20);
    print(clock_ms() - t0 >= 20);
}
