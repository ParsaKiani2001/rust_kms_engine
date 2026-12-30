use crate::backend::gpu::batch::GpuBatch;

pub fn draw(
    batch: &mut GpuBatch,
    time: f32,
    width: f32,
    height: f32,
) {
    // Desktop background
    batch.fill_rect(
        0.0,
        0.0,
        width,
        height,
        [0.045, 0.085, 0.16, 1.0],
    );

    // Ten animated windows
    for i in 0..10 {
        let phase = i as f32 * 0.74;

        let w = 340.0;
        let h = 220.0;

        let x = (width - w).max(0.0)
            * (0.5 + 0.43
                * (time * 0.7 + phase).sin());

        let y = (height - h - 60.0).max(0.0)
            * (0.5 + 0.43
                * (time * 0.5 + phase).cos());

        // Window shadow
        for spread in (1..=4).rev() {
            let s = spread as f32 * 3.0;

            batch.draw(
                [
                    x - s,
                    y - s + 8.0,
                    w + s * 2.0,
                    h + s * 2.0,
                ],
                [0.0, 0.0, 0.0, 0.055],
                14.0 + s,
            );
        }

        // Window body
        batch.draw(
            [x, y, w, h],
            [0.10, 0.17, 0.26, 0.825],
            14.0,
        );

        // Title bar
        batch.draw(
            [x + 12.0, y + 10.0, w - 24.0, 32.0],
            [0.45, 0.61, 0.82, 0.26],
            8.0,
        );

        // Controls
        batch.fill_circle(
            x + 26.0,
            y + 26.0,
            5.0,
            [1.0, 0.37, 0.34, 1.0],
        );

        batch.fill_circle(
            x + 44.0,
            y + 26.0,
            5.0,
            [1.0, 0.74, 0.18, 1.0],
        );

        batch.fill_circle(
            x + 62.0,
            y + 26.0,
            5.0,
            [0.15, 0.79, 0.25, 1.0],
        );

        // Thumbnail placeholder
        batch.draw(
            [x + 20.0, y + 57.0, 96.0, 96.0],
            [0.15, 0.55, 0.87, 0.9],
            12.0,
        );

        batch.fill_circle(
            x + 68.0,
            y + 105.0,
            26.0,
            [0.25, 0.95, 0.85, 0.9],
        );

        // Window content
        for row in 0..4 {
            batch.draw(
                [
                    x + 135.0,
                    y + 62.0 + row as f32 * 22.0,
                    175.0 - row as f32 * 14.0,
                    9.0,
                ],
                [0.75, 0.85, 1.0, 0.4],
                4.5,
            );
        }

        // Progress bar
        let progress =
            (0.5 + 0.5
                * (time + phase).sin())
            * 290.0;

        batch.draw(
            [x + 20.0, y + 182.0, 290.0, 10.0],
            [0.4, 0.5, 0.7, 0.35],
            5.0,
        );

        batch.draw(
            [x + 20.0, y + 182.0, progress, 10.0],
            [0.18, 0.81, 0.75, 1.0],
            5.0,
        );
    }

    // Taskbar
    batch.fill_rect(
        0.0,
        height - 52.0,
        width,
        52.0,
        [0.04, 0.06, 0.12, 0.86],
    );

    for i in 0..8 {
        let x =
            width / 2.0 - 200.0 + i as f32 * 50.0;

        batch.draw(
            [x, height - 44.0, 36.0, 36.0],
            [
                0.18 + i as f32 * 0.075,
                0.57,
                0.86,
                0.9,
            ],
            8.0,
        );
    }
}