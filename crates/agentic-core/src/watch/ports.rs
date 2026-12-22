pub trait LightFetchPort: Send + Sync {
    fn fetch(&self, url: &str) -> Result<String, String>;
}

pub trait BrowserCheckPort: Send + Sync {
    fn read_target(&self, url: &str, selector: &str) -> Result<String, String>;
}

pub trait NotifierPort: Send + Sync {
    fn notify(&self, title: &str, body: &str);
}
