use super::palette::color_name;
use super::pixels::Pixels;

const MAX_SAMPLE_SIDE: u32 = 240;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Samples {
    pub step: u32,
    pub columns: usize,
    pub rows: usize,
    pub labels: Vec<usize>,
    pub names: Vec<String>,
}

impl Samples {
    pub fn label(&self, column: usize, row: usize) -> usize {
        self.labels[row * self.columns + column]
    }

    pub fn name(&self, label: usize) -> &str {
        &self.names[label]
    }
}

pub fn sample(pixels: &Pixels) -> Samples {
    let step = pixels
        .width
        .max(pixels.height)
        .div_ceil(MAX_SAMPLE_SIDE)
        .max(1);
    let columns = (pixels.width / step).max(1) as usize;
    let rows = (pixels.height / step).max(1) as usize;
    let mut names: Vec<String> = Vec::new();
    let mut labels = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        for column in 0..columns {
            let x = (column as u32 * step + step / 2).min(pixels.width - 1);
            let y = (row as u32 * step + step / 2).min(pixels.height - 1);
            labels.push(intern(&mut names, color_name(pixels.at(x, y))));
        }
    }
    Samples {
        step,
        columns,
        rows,
        labels,
        names,
    }
}

fn intern(names: &mut Vec<String>, name: String) -> usize {
    if let Some(index) = names.iter().position(|known| *known == name) {
        return index;
    }
    names.push(name);
    names.len() - 1
}
