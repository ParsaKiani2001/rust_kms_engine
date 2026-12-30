#[derive(Debug, Clone, Copy)]
pub struct Tile {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

pub struct TileGrid {
    pub tiles: Vec<Tile>,
    pub columns: usize,
    pub rows: usize,
    pub size: usize,
}

impl TileGrid {
    pub fn new(
        width: usize,
        height: usize,
        size: usize,
    ) -> Self {
        assert!(size > 0);

        let columns = width.div_ceil(size);
        let rows = height.div_ceil(size);

        let mut tiles =
            Vec::with_capacity(columns * rows);

        for row in 0..rows {
            for column in 0..columns {
                let x = column * size;
                let y = row * size;

                tiles.push(Tile {
                    x,
                    y,
                    width: size.min(width - x),
                    height: size.min(height - y),
                });
            }
        }

        Self {
            tiles,
            columns,
            rows,
            size,
        }
    }

    #[inline]
    pub fn tile_index(
        &self,
        x: usize,
        y: usize,
    ) -> Option<usize> {
        let column = x / self.size;
        let row = y / self.size;

        if column >= self.columns || row >= self.rows {
            return None;
        }

        let index = row * self.columns + column;
        let tile = self.tiles.get(index)?;

        if x >= tile.x + tile.width
            || y >= tile.y + tile.height
        {
            return None;
        }

        Some(index)
    }
}