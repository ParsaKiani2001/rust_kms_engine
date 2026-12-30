use std::thread;

#[derive(Debug, Clone, Copy)]
pub struct RenderConfig {
    pub cpu_count: usize,
    pub worker_count: usize,
    pub tile_size: usize,
    pub tiles_x: usize,
    pub tiles_y: usize,
}

impl RenderConfig {
    pub fn new(width: usize, height: usize) -> Self {
        let cpu_count = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let tile_size = 64;

        let tiles_x = width.div_ceil(tile_size);
        let tiles_y = height.div_ceil(tile_size);

        let tile_count = tiles_x * tiles_y;

        let worker_count = cpu_count
            .saturating_sub(1)
            .max(1)
            .min(tile_count.max(1));

        Self {
            cpu_count,
            worker_count,
            tile_size,
            tiles_x,
            tiles_y,
        }
    }

    pub fn tile_count(&self) -> usize {
        self.tiles_x * self.tiles_y
    }

    pub fn print_info(&self) {
        println!("==============================");
        println!("CPU Threads : {}", self.cpu_count);
        println!("Workers     : {}", self.worker_count);
        println!("Tile Size   : {}x{}",
            self.tile_size,
            self.tile_size
        );
        println!("Tile Grid   : {}x{}",
            self.tiles_x,
            self.tiles_y
        );
        println!("Total Tiles : {}", self.tile_count());
        println!("==============================");
    }
}