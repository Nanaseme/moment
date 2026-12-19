//! Portable local storage. Everything lives in `<exe directory>\\RemindData`.

use crate::model::AppData;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;

#[derive(Clone, Debug)]
pub struct Store {
    pub data_dir: PathBuf,
    pub state_path: PathBuf,
    pub backup_path: PathBuf,
}

impl Store {
    pub fn beside_exe() -> Result<Self, String> {
        let dir = exe_directory().join("RemindData");
        Self::at(dir)
    }

    pub fn at(data_dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&data_dir).map_err(|e| {
            format!("无法在程序所在位置创建数据文件夹：\n{}\n\n{}\n\n请把「此刻」移动到可写目录后再运行。", data_dir.display(), e)
        })?;
        Ok(Self {
            state_path: data_dir.join("state.json"),
            backup_path: data_dir.join("state.backup.json"),
            data_dir,
        })
    }

    pub fn load_or_init(&self) -> Result<(AppData, Option<String>), String> {
        match fs::read(&self.state_path) {
            Ok(bytes) => match serde_json::from_slice::<AppData>(&bytes) {
                Ok(mut data) => {
                    // Keep generated state internally consistent even if a hand-edited ID collides.
                    let max_id = data
                        .presets
                        .iter()
                        .map(|p| p.id)
                        .chain(data.once.iter().map(|o| o.id))
                        .chain(data.days.values().flat_map(|d| d.tasks.iter().map(|t| t.id)))
                        .max()
                        .unwrap_or(0);
                    data.next_id = data.next_id.max(max_id + 1);
                    let migrated = crate::model::migrate(&mut data);
                    data.version = crate::model::APP_VERSION;
                    if migrated {
                        self.save(&data)?;
                    }
                    Ok((data, None))
                }
                Err(e) => {
                    let _ = fs::copy(&self.state_path, self.data_dir.join("state.corrupt.json"));
                    let data = AppData::fresh();
                    self.save(&data)?;
                    Ok((data, Some(format!("数据文件无法读取，已备份为 state.corrupt.json 并恢复默认预设（{}）", e))))
                }
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {
                let data = AppData::fresh();
                self.save(&data)?;
                Ok((data, None))
            }
            Err(e) => Err(format!("无法读取数据文件：{}\n{}", self.state_path.display(), e)),
        }
    }

    pub fn save(&self, data: &AppData) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(data).map_err(|e| format!("无法序列化数据：{e}"))?;
        let tmp = self.data_dir.join("state.json.tmp");
        fs::write(&tmp, &bytes).map_err(|e| format!("无法写入数据文件：{}\n{}", tmp.display(), e))?;
        if self.state_path.exists() {
            let _ = fs::copy(&self.state_path, &self.backup_path);
        }
        fs::rename(&tmp, &self.state_path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("无法保存数据文件：{}\n{}", self.state_path.display(), e)
        })?;
        Ok(())
    }

    pub fn display_dir(&self) -> String {
        self.data_dir.to_string_lossy().to_string()
    }
}

pub fn exe_directory() -> PathBuf {
    let mut buf = vec![0u16; 32768];
    let len = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
    if len == 0 {
        return PathBuf::from(".");
    }
    let os = OsString::from_wide(&buf[..len]);
    let path = PathBuf::from(os);
    path.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."))
}

pub fn exe_path() -> PathBuf {
    let mut buf = vec![0u16; 32768];
    let len = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
    PathBuf::from(OsString::from_wide(&buf[..len]))
}

pub fn save_or_note(store: &Store, data: &AppData) -> Option<String> {
    store.save(data).err()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_inside_workspace() {
        let dir = std::env::current_dir().unwrap().join("target").join("storage-test");
        let _ = fs::remove_dir_all(&dir);
        let store = Store::at(dir).unwrap();
        let (mut data, notice) = store.load_or_init().unwrap();
        assert!(notice.is_none());
        assert_eq!(data.presets.len(), 3);
        data.settings.volume = 77;
        store.save(&data).unwrap();
        let (loaded, notice) = store.load_or_init().unwrap();
        assert!(notice.is_none());
        assert_eq!(loaded.settings.volume, 77);
        assert!(store.backup_path.exists());
    }
}
