use crate::desktop::DesktopControl;

use super::marks::MarkStore;

impl DesktopControl {
    pub async fn click_mark(
        &self,
        store: &MarkStore,
        number: usize,
        snapshot: Option<u64>,
        double: bool,
    ) -> Result<(i32, i32), String> {
        let (x, y) = store.resolve(number, snapshot)?;
        self.click(f64::from(x), f64::from(y), double).await?;
        store.invalidate();
        Ok((x, y))
    }
}
