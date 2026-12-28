use crate::desktop::DesktopControl;

impl DesktopControl {
    pub async fn click_mark(
        &self,
        number: usize,
        snapshot: Option<u64>,
        double: bool,
    ) -> Result<(i32, i32), String> {
        let (x, y) = self.marks().resolve(number, snapshot)?;
        self.click(f64::from(x), f64::from(y), double).await?;
        Ok((x, y))
    }

    pub async fn type_mark(
        &self,
        number: usize,
        snapshot: Option<u64>,
        text: &str,
    ) -> Result<(i32, i32), String> {
        let point = self.click_mark(number, snapshot, false).await?;
        self.paste_text(text, true).await?;
        Ok(point)
    }
}
