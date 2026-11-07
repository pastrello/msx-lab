//! Portable BIOS paths only; vendor ROM contents are never copied.
use msx_lab::{Emulator, Model};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Settings {
    pub model: Model,
    pub msx1: Option<PathBuf>,
    pub msx2: Option<PathBuf>,
    pub ext: Option<PathBuf>,
}
impl Settings {
    pub fn load(path: &Path) -> Result<Self, String> {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }
    fn parse(text: &str) -> Result<Self, String> {
        let mut s = Self::default();
        for line in text.lines() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').ok_or("Expected key=value")?;
            let path = || (!value.is_empty()).then(|| PathBuf::from(value));
            match key.trim() {
                "machine" => {
                    s.model = match value {
                        "msx1" => Model::Msx1,
                        "msx2" => Model::Msx2,
                        _ => return Err("machine must be msx1 or msx2".into()),
                    }
                }
                "msx1" => s.msx1 = path(),
                "msx2" => s.msx2 = path(),
                "msx2_ext" => s.ext = path(),
                _ => return Err(format!("Unknown configuration key: {key}")),
            }
        }
        Ok(s)
    }
    pub fn paths(&self, model: Model) -> (Option<PathBuf>, Option<PathBuf>) {
        match model {
            Model::Msx1 => (self.msx1.clone(), None),
            Model::Msx2 => (self.msx2.clone(), self.ext.clone()),
        }
    }
    /// Called only after the complete BIOS pair has loaded successfully.
    pub fn remember(
        &mut self,
        model: Model,
        main: &Path,
        ext: Option<&Path>,
    ) -> Result<(), String> {
        let absolute = |p: &Path| std::path::absolute(p).map_err(|e| e.to_string());
        let main = absolute(main)?;
        let ext = ext.map(absolute).transpose()?;
        if model == Model::Msx2 && ext.is_none() {
            return Err("MSX2 needs BIOS + EXT".into());
        }
        match model {
            Model::Msx1 => self.msx1 = Some(main),
            Model::Msx2 => {
                self.msx2 = Some(main);
                self.ext = ext;
            }
        }
        self.model = model;
        Ok(())
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        fn value(path: &Option<PathBuf>) -> Result<&str, String> {
            let s = path
                .as_deref()
                .unwrap_or(Path::new(""))
                .to_str()
                .ok_or("Configuration requires UTF-8 paths")?;
            if s.contains(['\r', '\n']) {
                return Err("Newlines are not supported in BIOS paths".into());
            }
            Ok(s)
        }
        let data = format!(
            "# MSX Lab - BIOS paths (UTF-8)\nmachine={}\nmsx1={}\nmsx2={}\nmsx2_ext={}\n",
            if self.model == Model::Msx2 {
                "msx2"
            } else {
                "msx1"
            },
            value(&self.msx1)?,
            value(&self.msx2)?,
            value(&self.ext)?
        );
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let result = (|| -> std::io::Result<()> {
            use std::io::Write;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            let written = file
                .write_all(data.as_bytes())
                .and_then(|()| file.sync_all());
            drop(file);
            let result = written.and_then(|()| fs::rename(&tmp, path));
            if result.is_err() {
                let _ = fs::remove_file(&tmp);
            }
            result
        })();
        result.map_err(|e| format!("{}: {e}", path.display()))
    }
    #[cfg(all(feature = "desktop", windows))]
    pub fn boot(&self, model: Model) -> Result<Emulator, String> {
        let (main, ext) = self.paths(model);
        let main = main.ok_or("Configure a BIOS deste modelo pelo menu primeiro")?;
        load_bios(model, &main, ext.as_deref())
    }
}
pub fn load_bios(model: Model, main: &Path, ext: Option<&Path>) -> Result<Emulator, String> {
    let read = |p: &Path| fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let rom = read(main)?;
    let sub = ext.map(read).transpose()?;
    Emulator::with_model(model, &rom, sub.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_paths_round_trip_and_atomic_replacement() {
        let root = std::env::temp_dir().join(format!("msx-settings-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("bios.ini");
        let mut s = Settings::default();
        s.remember(Model::Msx1, &root.join("Básic = MSX.ROM"), None)
            .unwrap();
        s.save(&path).unwrap();
        s.remember(
            Model::Msx2,
            &root.join("MSX2.ROM"),
            Some(&root.join("MSX2EXT.ROM")),
        )
        .unwrap();
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), s);
        assert!(s.msx1.is_some());
        assert!(Settings::parse("machine=other").is_err());
        assert!(Settings::parse("msx1=first\ninvalid").is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
