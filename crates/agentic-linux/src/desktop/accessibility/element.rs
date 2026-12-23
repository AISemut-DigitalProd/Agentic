#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiElement {
    pub role: String,
    pub name: String,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl UiElement {
    pub fn center(&self) -> (i32, i32) {
        ((self.left + self.right) / 2, (self.top + self.bottom) / 2)
    }

    pub fn shifted(&self, dx: i32, dy: i32) -> Self {
        Self {
            role: self.role.clone(),
            name: self.name.clone(),
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
        }
    }
}
