use std::fs::File;
use std::fs::OpenOptions;
use std::os::fd::{AsFd, BorrowedFd};
use drm::control::Device as ControlDevice;

pub struct DrmCard{file:File}
impl DrmCard{
    pub fn open(path: &str)-> std::io::Result<Self>{
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        Ok(Self { file })
    }
}
impl AsFd for DrmCard{
    fn as_fd(&self) -> BorrowedFd<'_>{
        self.file.as_fd()
    }
}
impl drm::Device for DrmCard {}
impl ControlDevice for DrmCard {}