use std::fs;
use std::path::Path;

/// Salah ketik nama halaman baru terlihat sebagai layar kosong di browser, jadi dicek di sini.
#[test]
fn semua_halaman_yang_dirender_ada_filenya() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    // Dirender lewat variabel atau oleh framework, jadi tidak terbaca di bawah.
    for name in ["Error", "Maintenance", "ComingSoon"] {
        assert!(
            root.join("frontend/pages").join(format!("{name}.vue")).is_file(),
            "{name}"
        );
    }
    let mut found = 0;
    let mut folders = vec![root.join("backend")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let source = fs::read_to_string(&path).unwrap();
            for call in source.split("inertia::render(").skip(1) {
                let Some(name) = call
                    .trim_start()
                    .strip_prefix('"')
                    .and_then(|rest| rest.split('"').next())
                else {
                    continue;
                };
                let page = root.join("frontend/pages").join(format!("{name}.vue"));
                assert!(
                    page.is_file(),
                    "{name} dipakai di {} tapi filenya tidak ada",
                    path.display()
                );
                found += 1;
            }
        }
    }
    assert!(found > 20, "hanya {found} halaman yang terbaca");
}
