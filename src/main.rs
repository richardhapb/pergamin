use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, Write},
    path::PathBuf,
};

const DB_NAME: &str = "data.pm";

struct Pergamin {
    db: File,
    corr: u32,
}

impl Pergamin {
    fn new(location: &PathBuf) -> io::Result<Self> {
        let mut pergamin = Self {
            db: OpenOptions::new()
                .read(true)
                .append(true)
                .create(true)
                .truncate(false)
                .open(location)?,
            corr: 0,
        };

        pergamin.corr = pergamin.get_last_corr()? + 1;

        Ok(pergamin)
    }

    fn set(&mut self, value: &str) -> io::Result<()> {
        let corr = self.corr;
        self.corr += 1;

        let buf = format!("{corr},{value}\n");
        self.db.write_all(buf.as_bytes())?;

        self.db.rewind()?;

        Ok(())
    }

    fn get(&mut self, index: u32) -> io::Result<Option<String>> {
        let mut file_content = String::new();
        self.db.read_to_string(&mut file_content)?;

        for line in file_content.lines() {
            let Some(corr_raw) = line.split_once(",") else {
                continue;
            };

            let Ok(corr) = corr_raw.0.parse() else {
                continue;
            };

            if index == corr {
                return Ok(Some(corr_raw.1.to_string()));
            }
        }

        Ok(None)
    }

    fn get_last_corr(&mut self) -> io::Result<u32> {
        let mut file_content = String::new();
        self.db.read_to_string(&mut file_content)?;
        let mut max = 0;
        for line in file_content.lines() {
            let Some(corr_raw) = line.split_once(",") else {
                continue;
            };

            let Ok(corr) = corr_raw.0.parse() else {
                continue;
            };

            max = max.max(corr);
        }

        self.db.rewind()?;

        Ok(max)
    }
}

fn main() {
    let mut pm = Pergamin::new(&PathBuf::from(DB_NAME)).unwrap();
    pm.set("Hello").unwrap();
    let found = pm.get(1).unwrap();

    println!("Found? {found:?}");
}
