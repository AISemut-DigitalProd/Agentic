use std::io;

pub trait SecretBackend: Send + Sync {
    fn read(&self) -> io::Result<Option<String>>;
    fn write(&self, contents: &str) -> io::Result<()>;
    fn clear(&self) -> io::Result<()>;
}
