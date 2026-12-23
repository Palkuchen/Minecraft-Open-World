//! Keeps one file per figure and answers only after the change is on disk.

use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use thiserror::Error;

use crate::{
    custody::{Custody, CustodyError},
    protocol::{Request, Response},
};

const FILE_EXTENSION: &str = "json";
const TEMPORARY_EXTENSION: &str = "tmp";

#[derive(Debug, Error)]
pub enum StoreError {
    #[error(transparent)]
    Custody(#[from] CustodyError),
    #[error("invalid figure id {0:?}")]
    InvalidFigure(String),
    #[error("storage failed: {0}")]
    Io(#[from] io::Error),
    #[error("stored figure is unreadable: {0}")]
    Format(#[from] serde_json::Error),
}

pub struct Store {
    directory: PathBuf,
    figures: HashMap<String, Custody>,
}

impl Store {
    pub fn open(directory: impl Into<PathBuf>) -> Result<Self, StoreError> {
        let directory = directory.into();
        fs::create_dir_all(&directory)?;
        let mut figures = HashMap::new();
        for entry in fs::read_dir(&directory)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == FILE_EXTENSION)
                && let Some(figure) = path.file_stem().and_then(|stem| stem.to_str())
            {
                figures.insert(
                    figure.to_owned(),
                    serde_json::from_slice(&fs::read(&path)?)?,
                );
            }
        }
        Ok(Self { directory, figures })
    }

    pub fn handle(&mut self, request: Request) -> Response {
        match self.apply(request) {
            Ok(response) => response,
            Err(StoreError::Custody(error)) => Response::Refused(error),
            Err(error) => Response::Failed(error.to_string()),
        }
    }

    fn apply(&mut self, request: Request) -> Result<Response, StoreError> {
        match request {
            Request::LevelStarted { level } => self.level_started(&level)?,
            Request::Claim { figure, level } => return self.claim(&figure, &level),
            Request::Release {
                figure,
                from,
                to,
                snapshot,
            } => self.change(&figure, |custody| custody.release(&from, &to, snapshot))?,
            Request::Abort { figure, from } => {
                self.change(&figure, |custody| custody.abort(&from))?;
            }
            Request::Save {
                figure,
                level,
                snapshot,
            } => self.change(&figure, |custody| custody.save(&level, snapshot))?,
            Request::Leave {
                figure,
                level,
                snapshot,
            } => self.change(&figure, |custody| custody.leave(&level, snapshot))?,
        }
        Ok(Response::Done)
    }

    fn claim(&mut self, figure: &str, level: &str) -> Result<Response, StoreError> {
        let mut custody = match self.figures.get(figure) {
            Some(custody) => custody.clone(),
            None => Custody::new(level),
        };
        custody.claim(level)?;
        let snapshot = custody.snapshot.clone();
        self.commit(figure, custody)?;
        Ok(Response::Claimed { snapshot })
    }

    fn level_started(&mut self, level: &str) -> Result<(), StoreError> {
        let mut stranded = Vec::new();
        for (figure, custody) in &self.figures {
            let mut custody = custody.clone();
            if custody.level_started(level) {
                stranded.push((figure.clone(), custody));
            }
        }
        for (figure, custody) in stranded {
            self.commit(&figure, custody)?;
        }
        Ok(())
    }

    fn change(
        &mut self,
        figure: &str,
        change: impl FnOnce(&mut Custody) -> Result<(), CustodyError>,
    ) -> Result<(), StoreError> {
        let mut custody = self
            .figures
            .get(figure)
            .cloned()
            .ok_or(CustodyError::Unknown)?;
        change(&mut custody)?;
        self.commit(figure, custody)
    }

    fn commit(&mut self, figure: &str, custody: Custody) -> Result<(), StoreError> {
        write_figure(&self.directory, figure, &custody)?;
        self.figures.insert(figure.to_owned(), custody);
        Ok(())
    }
}

fn write_figure(directory: &Path, figure: &str, custody: &Custody) -> Result<(), StoreError> {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    if figure.is_empty() || !figure.chars().all(is_plain) {
        return Err(StoreError::InvalidFigure(figure.to_owned()));
    }
    let target = directory.join(figure).with_extension(FILE_EXTENSION);
    let temporary = target.with_extension(TEMPORARY_EXTENSION);
    let mut file = File::create(&temporary)?;
    file.write_all(&serde_json::to_vec(custody)?)?;
    file.sync_data()?;
    fs::rename(&temporary, &target)?;
    Ok(())
}
