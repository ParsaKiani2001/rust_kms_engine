use rayon::{ThreadPool, ThreadPoolBuilder};

use super::config::RenderConfig;

pub struct RenderScheduler {
    pool: ThreadPool,
    config: RenderConfig,
}

impl RenderScheduler {
    pub fn new(
        width: usize,
        height: usize,
    ) -> Result<Self, rayon::ThreadPoolBuildError> {

        let config = RenderConfig::new(width, height);

        let pool = ThreadPoolBuilder::new()
            .num_threads(config.worker_count)
            .thread_name(|index| {
                format!("kms-worker-{}", index)
            })
            .build()?;

        config.print_info();

        Ok(Self {
            pool,
            config,
        })
    }

    #[inline]
    pub fn worker_count(&self) -> usize {
        self.config.worker_count
    }

    #[inline]
    pub fn config(&self) -> &RenderConfig {
        &self.config
    }

    #[inline]
    pub fn execute<F, R>(&self, task: F) -> R
    where
        F: FnOnce() -> R + Send,
        R: Send,
    {
        self.pool.install(task)
    }
}