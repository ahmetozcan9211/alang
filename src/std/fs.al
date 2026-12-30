// std/fs: dosya sistemi. Dosya okuma/yazma (read_file, write_file) her programda
// zaten vardır; bu modül klasörleri ve dosya bilgilerini ekler.
//
//     import "std/fs";

extern include "handles.c";
extern include "os.c";

extern fn al_sys_fs_exists(path: str) -> bool;
extern fn al_sys_fs_is_dir(path: str) -> bool;
extern fn al_sys_fs_remove(path: str) -> Result<int, str>;
extern fn al_sys_fs_mkdir(path: str) -> Result<int, str>;
extern fn al_sys_fs_list(path: str) -> Result<str, str>;
extern fn al_sys_fs_append(path: str, data: str) -> Result<int, str>;

// Dosya ya da klasör var mı?
pub fn path_exists(path: str) -> bool {
    return al_sys_fs_exists(path);
}

// Yol bir klasör mü?
pub fn is_dir(path: str) -> bool {
    return al_sys_fs_is_dir(path);
}

// Dosyayı ya da boş klasörü siler.
pub fn remove_path(path: str) -> Result<int, str> {
    return al_sys_fs_remove(path);
}

// Klasörü üst klasörleriyle birlikte oluşturur; zaten varsa hata değildir.
pub fn create_dir(path: str) -> Result<int, str> {
    return al_sys_fs_mkdir(path);
}

// Klasördeki girdilerin adları (alfabetik).
pub fn list_dir(path: str) -> Result<[str], str> {
    let s = al_sys_fs_list(path)?;
    if s.len() == 0 {
        return Ok([]);
    }
    return Ok(s.split("\n"));
}

// Dosyanın sonuna ekler (dosya yoksa oluşturur); yazılan bayt sayısını döndürür.
pub fn append_file(path: str, content: str) -> Result<int, str> {
    return al_sys_fs_append(path, content);
}

// Yolları birleştirir: join_path("veri", "a.txt") → "veri/a.txt"
pub fn join_path(a: str, b: str) -> str {
    if a.len() == 0 || b.starts_with("/") {
        return b;
    }
    if a.ends_with("/") || a.ends_with("\\") {
        return a + b;
    }
    return a + "/" + b;
}
