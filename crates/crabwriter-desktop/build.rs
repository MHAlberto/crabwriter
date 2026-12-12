use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    if env::var("TARGET").is_ok_and(|t| t.ends_with("-windows-msvc")) {
        let icon = PathBuf::from("../../assets/brand/crabwriter.ico")
            .canonicalize()
            .expect("icono");
        println!("cargo:rerun-if-changed=../../assets/brand/crabwriter.ico");
        let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let rc = dir.join("icon.rc");
        let res = dir.join("icon.res");
        fs::write(
            &rc,
            format!(
                "1 ICON \"{}\"\n",
                icon.display()
                    .to_string()
                    .trim_start_matches(r"\\?\")
                    .replace('\\', "/")
            ),
        )
        .unwrap();
        let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
            .join("Windows Kits/10/bin");
        let compiler = fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|d| d.path().join("x64/rc.exe"))
            .filter(|p| p.is_file())
            .max()
            .unwrap_or_else(|| "rc.exe".into());
        let status = Command::new(compiler)
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg(&rc)
            .status()
            .expect("Se requiere rc.exe del SDK de Windows");
        assert!(status.success(), "Error al compilar el icono de Windows");
        println!("cargo:rustc-link-arg-bin=crabwriter={}", res.display());
    }
}
