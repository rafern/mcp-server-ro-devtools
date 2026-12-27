use std::{env::{consts::OS, home_dir, temp_dir}, fs::{File, OpenOptions, create_dir_all}, io::{Error, Write}, path::{Path, PathBuf}};

use time::Timestamp;

#[derive(Debug, PartialEq, PartialOrd)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug)]
pub struct Logger {
    file: File,
    level: LogLevel,
}

fn make_dir_or_exists(path: &PathBuf) -> bool {
    if !path.is_dir() {
        create_dir_all(path).is_ok()
    } else {
        true
    }
}

impl Logger {
    pub fn new<P: AsRef<Path>>(level: LogLevel, path: P) -> Result<Self, Error> {
        Ok(Logger {
            file: OpenOptions::new().append(true).create(true).open(path)?,
            level,
        })
    }

    pub fn new_standard(level: LogLevel, dir_name: &str) -> Result<Self, Error> {
        let app_dir = match home_dir() {
            Some(mut app_dir) => {
                match OS {
                    // XXX i only use linux, so i don't know if other OSes
                    //     follow xdg specs. windows was added because it's
                    //     popular, but untested
                    "linux" => {
                        app_dir.push(".local");
                        app_dir.push("share");
                        app_dir.push(dir_name);
                        Some(app_dir)
                    },
                    "windows" => {
                        app_dir.push("AppData");
                        app_dir.push("Local");
                        app_dir.push(dir_name);
                        Some(app_dir)
                    },
                    &_ => None,
                }
            },
            None => None,
        };

        if let Some(mut app_dir) = app_dir {
            if make_dir_or_exists(&app_dir) {
                app_dir.push(format!("{}.log", Timestamp::now()));
                return Self::new(level, app_dir);
            }
        }

        let mut path = temp_dir();
        path.push(format!("{dir_name}_{}.log", Timestamp::now()));
        Self::new(level, path)
    }

    fn log(&mut self, tag: &str, level: LogLevel, msg: String) -> Result<(), Error> {
        if self.level <= level {
            self.file.write_all(&format!("[{} {tag}] {msg}\n", Timestamp::now()).into_bytes())
        } else {
            Ok(())
        }
    }

    #[allow(dead_code)]
    pub fn debug(&mut self, msg: String) -> Result<(), Error> {
        self.log("DEBUG", LogLevel::Debug, msg)
    }

    #[allow(dead_code)]
    pub fn info(&mut self, msg: String) -> Result<(), Error> {
        self.log("INFO", LogLevel::Info, msg)
    }

    #[allow(dead_code)]
    pub fn warn(&mut self, msg: String) -> Result<(), Error> {
        self.log("WARN", LogLevel::Warn, msg)
    }

    #[allow(dead_code)]
    pub fn error(&mut self, msg: String) -> Result<(), Error> {
        self.log("ERROR", LogLevel::Error, msg)
    }
}