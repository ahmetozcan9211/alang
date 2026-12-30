//! Yorumlayıcı (`alang interp`) için standart kütüphanenin C fonksiyonlarının Rust
//! karşılıkları. Davranış ve hata mesajları `src/std/*.c` ile aynı tutulur.

use alang::sys::{Arg, Val};
use std::fs;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::Path;
use std::time::Duration;

enum H {
    Free,
    Tcp(TcpStream),
    Listen(TcpListener),
    Udp(UdpSocket, Option<String>),
    Proc(i64, Vec<u8>, Vec<u8>),
}

#[derive(Default)]
pub struct Native {
    hs: Vec<H>,
}

const BAD: &str = "geçersiz ya da kapatılmış tanıtıcı";

/// C'deki strerror ile aynı metin ("No such file or directory").
pub fn io_msg(e: &io::Error) -> String {
    let m = e.to_string();
    match m.find(" (os error") {
        Some(i) => m[..i].to_string(),
        None => m,
    }
}

fn net_err(e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => "zaman aşımı".into(),
        _ => io_msg(&e),
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn port_ok(p: i64, allow0: bool) -> Result<u16, String> {
    if p < if allow0 { 0 } else { 1 } || p > 65535 {
        return Err(format!("geçersiz port: {}", p));
    }
    Ok(p as u16)
}

fn resolve(host: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
    let h = if host.is_empty() { "0.0.0.0" } else { host };
    (h, port).to_socket_addrs().map(|a| a.collect()).map_err(|e| {
        let m = io_msg(&e);
        let m = m.strip_prefix("failed to lookup address information: ").unwrap_or(&m).to_string();
        format!("adres çözümlenemedi: {} ({})", host, m)
    })
}

impl Native {
    fn add(&mut self, h: H) -> i64 {
        self.hs.push(h);
        self.hs.len() as i64
    }
    fn get(&mut self, h: i64) -> Option<&mut H> {
        if h < 1 {
            return None;
        }
        self.hs.get_mut(h as usize - 1)
    }

    pub fn call(&mut self, name: &str, a: &[Arg]) -> Result<Val, String> {
        let s = |i: usize| text(a[i].bytes());
        Ok(match name {
            // ---- TCP ----
            "al_sys_tcp_connect" => {
                let port = port_ok(a[1].int(), false)?;
                let addrs = resolve(&s(0), port)?;
                let mut last = String::from("bağlanılamadı");
                for ad in addrs {
                    let r = if a[2].int() > 0 {
                        TcpStream::connect_timeout(&ad, Duration::from_millis(a[2].int() as u64))
                    } else {
                        TcpStream::connect(ad)
                    };
                    match r {
                        Ok(t) => return Ok(Val::I(self.add(H::Tcp(t)))),
                        Err(e) => last = net_err(e),
                    }
                }
                return Err(last);
            }
            "al_sys_tcp_listen" => {
                let port = port_ok(a[1].int(), true)?;
                let addrs = resolve(&s(0), port)?;
                let mut last = String::from("dinlenemedi");
                for ad in addrs {
                    match TcpListener::bind(ad) {
                        Ok(l) => return Ok(Val::I(self.add(H::Listen(l)))),
                        Err(e) => last = io_msg(&e),
                    }
                }
                return Err(last);
            }
            "al_sys_tcp_accept" => {
                let Some(H::Listen(l)) = self.get(a[0].int()) else { return Err(BAD.into()) };
                let (t, _) = l.accept().map_err(net_err)?;
                Val::I(self.add(H::Tcp(t)))
            }
            "al_sys_tcp_send" => {
                let Some(H::Tcp(t)) = self.get(a[0].int()) else { return Err(BAD.into()) };
                t.write_all(a[1].bytes()).map_err(net_err)?;
                Val::I(a[1].bytes().len() as i64)
            }
            "al_sys_tcp_recv" => {
                let Some(H::Tcp(t)) = self.get(a[0].int()) else { return Err(BAD.into()) };
                let max = a[1].int();
                if max < 1 {
                    return Err("recv: uzunluk pozitif olmalı".into());
                }
                let mut buf = vec![0u8; max.min(1 << 24) as usize];
                let n = loop {
                    match t.read(&mut buf) {
                        Ok(n) => break n,
                        Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                        Err(e) => return Err(net_err(e)),
                    }
                };
                buf.truncate(n);
                Val::S(buf)
            }
            "al_sys_tcp_close" => {
                if let Some(h) = self.get(a[0].int()) {
                    if matches!(h, H::Tcp(_) | H::Listen(_) | H::Udp(..)) {
                        *h = H::Free;
                    }
                }
                Val::V
            }
            "al_sys_tcp_port" => {
                let addr = match self.get(a[0].int()) {
                    Some(H::Tcp(t)) => t.local_addr(),
                    Some(H::Listen(l)) => l.local_addr(),
                    Some(H::Udp(u, _)) => u.local_addr(),
                    _ => return Err(BAD.into()),
                };
                Val::I(addr.map(|x| x.port() as i64).unwrap_or(0))
            }
            "al_sys_tcp_peer" => {
                let addr = match self.get(a[0].int()) {
                    Some(H::Tcp(t)) => t.peer_addr().ok(),
                    Some(H::Listen(_)) | Some(H::Udp(..)) => None,
                    _ => return Err(BAD.into()),
                };
                Val::S(addr.map(|x| x.to_string()).unwrap_or_default().into_bytes())
            }
            "al_sys_tcp_timeout" => {
                let ms = a[1].int();
                if ms < 0 {
                    return Err("zaman aşımı negatif olamaz".into());
                }
                let d = if ms == 0 { None } else { Some(Duration::from_millis(ms as u64)) };
                match self.get(a[0].int()) {
                    Some(H::Tcp(t)) => {
                        t.set_read_timeout(d).map_err(net_err)?;
                        t.set_write_timeout(d).map_err(net_err)?;
                    }
                    Some(H::Udp(u, _)) => {
                        u.set_read_timeout(d).map_err(net_err)?;
                        u.set_write_timeout(d).map_err(net_err)?;
                    }
                    Some(H::Listen(_)) => {}
                    _ => return Err(BAD.into()),
                }
                Val::I(0)
            }
            // ---- UDP ----
            "al_sys_udp_bind" => {
                let port = port_ok(a[1].int(), true)?;
                let addrs = resolve(&s(0), port)?;
                let mut last = String::from("bağlanılamadı");
                for ad in addrs {
                    match UdpSocket::bind(ad) {
                        Ok(u) => return Ok(Val::I(self.add(H::Udp(u, None)))),
                        Err(e) => last = io_msg(&e),
                    }
                }
                return Err(last);
            }
            "al_sys_udp_send" => {
                let port = port_ok(a[2].int(), false)?;
                let host = s(1);
                let Some(H::Udp(u, _)) = self.get(a[0].int()) else { return Err(BAD.into()) };
                let v6 = u.local_addr().map(|x| x.is_ipv6()).unwrap_or(false);
                let addrs = resolve(&host, port)?;
                let Some(ad) = addrs.into_iter().find(|x| x.is_ipv6() == v6) else {
                    return Err(format!("adres çözümlenemedi: {}", host));
                };
                Val::I(u.send_to(a[3].bytes(), ad).map_err(net_err)? as i64)
            }
            "al_sys_udp_recv" => {
                let Some(H::Udp(u, from)) = self.get(a[0].int()) else { return Err(BAD.into()) };
                let max = a[1].int();
                if max < 1 {
                    return Err("recv: uzunluk pozitif olmalı".into());
                }
                let mut buf = vec![0u8; max.min(65536) as usize];
                let (n, src) = u.recv_from(&mut buf).map_err(net_err)?;
                buf.truncate(n);
                *from = Some(src.to_string());
                Val::S(buf)
            }
            "al_sys_udp_from" => {
                let Some(H::Udp(_, from)) = self.get(a[0].int()) else { return Err(BAD.into()) };
                Val::S(from.clone().unwrap_or_default().into_bytes())
            }
            "al_sys_dns_lookup" => {
                let addrs = resolve(&s(0), 0)?;
                let mut out: Vec<String> = vec![];
                for ad in addrs {
                    let ip = ad.ip().to_string();
                    if !out.contains(&ip) {
                        out.push(ip);
                    }
                }
                Val::S(out.join("\n").into_bytes())
            }
            // ---- süreçler ----
            "al_sys_proc_run" => {
                let prog = s(0);
                let mut c = std::process::Command::new(&prog);
                c.args(a[1].strs().iter().map(|x| text(x)));
                c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
                let _ = io::stdout().flush();
                let mut child = c.spawn().map_err(|e| format!("'{}' çalıştırılamadı: {}", prog, io_msg(&e)))?;
                let input = a[2].bytes().to_vec();
                let mut stdin = child.stdin.take();
                let w = std::thread::spawn(move || {
                    if let Some(si) = stdin.as_mut() {
                        let _ = si.write_all(&input);
                    }
                    drop(stdin);
                });
                let out = child.wait_with_output().map_err(|e| io_msg(&e))?;
                let _ = w.join();
                let code = match out.status.code() {
                    Some(c) => c as i64,
                    None => {
                        #[cfg(unix)]
                        {
                            use std::os::unix::process::ExitStatusExt;
                            out.status.signal().map(|s| 128 + s as i64).unwrap_or(-1)
                        }
                        #[cfg(not(unix))]
                        {
                            -1
                        }
                    }
                };
                Val::I(self.add(H::Proc(code, out.stdout, out.stderr)))
            }
            "al_sys_proc_code" | "al_sys_proc_stdout" | "al_sys_proc_stderr" => {
                let Some(H::Proc(code, o, e)) = self.get(a[0].int()) else { return Err(BAD.into()) };
                match name {
                    "al_sys_proc_code" => Val::I(*code),
                    "al_sys_proc_stdout" => Val::S(o.clone()),
                    _ => Val::S(e.clone()),
                }
            }
            "al_sys_proc_free" => {
                if let Some(h) = self.get(a[0].int()) {
                    if matches!(h, H::Proc(..)) {
                        *h = H::Free;
                    }
                }
                Val::V
            }
            "al_sys_env_get" => match std::env::var_os(s(0)) {
                Some(v) => Val::S(v.to_string_lossy().into_owned().into_bytes()),
                None => return Err(format!("ortam değişkeni tanımlı değil: {}", s(0))),
            },
            "al_sys_sleep_ms" => {
                if a[0].int() > 0 {
                    std::thread::sleep(Duration::from_millis(a[0].int() as u64));
                }
                Val::V
            }
            // ---- dosya sistemi ----
            "al_sys_fs_exists" => Val::B(fs::metadata(s(0)).is_ok()),
            "al_sys_fs_is_dir" => Val::B(fs::metadata(s(0)).map(|m| m.is_dir()).unwrap_or(false)),
            "al_sys_fs_remove" => {
                let p = s(0);
                let r = if Path::new(&p).is_dir() { fs::remove_dir(&p) } else { fs::remove_file(&p) };
                r.map_err(|e| format!("{}: {}", p, io_msg(&e)))?;
                Val::I(0)
            }
            "al_sys_fs_mkdir" => {
                let p = s(0);
                fs::create_dir_all(&p).map_err(|e| {
                    if Path::new(&p).exists() {
                        "klasör oluşturulamadı (aynı adda bir dosya var)".to_string()
                    } else {
                        format!("{}: {}", p, io_msg(&e))
                    }
                })?;
                Val::I(0)
            }
            "al_sys_fs_list" => {
                let p = s(0);
                let rd = fs::read_dir(&p).map_err(|e| format!("{}: {}", p, io_msg(&e)))?;
                let mut names: Vec<Vec<u8>> = rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned().into_bytes()).collect();
                names.sort();
                Val::S(names.join(&b'\n'))
            }
            "al_sys_fs_append" => {
                let p = s(0);
                let mut f = fs::OpenOptions::new().append(true).create(true).open(&p).map_err(|e| format!("{}: {}", p, io_msg(&e)))?;
                f.write_all(a[1].bytes()).map_err(|_| "yazma tamamlanamadı".to_string())?;
                Val::I(a[1].bytes().len() as i64)
            }
            _ => return Err(format!("C fonksiyonu '{}' yorumlayıcıda çalıştırılamaz; programı 'alang run' ile çalıştırın", name)),
        })
    }
}
