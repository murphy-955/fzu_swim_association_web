use arc_swap::ArcSwap;
use daachorse::{DoubleArrayAhoCorasick, DoubleArrayAhoCorasickBuilder, MatchKind};
use std::collections::HashSet;
use std::sync::Arc;

pub struct SensitiveFilter {
    // ArcSwap 保证读路径无锁：load() 只解一次引用计数
    inner: ArcSwap<DoubleArrayAhoCorasick<usize>>,
}

impl SensitiveFilter {
    pub fn from_dict_text(text: &str) -> Self {
        let words = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(String::from)
            .collect();
        Self::new(words)
    }

    pub fn new(words: Vec<String>) -> Self {
        // 词库非空校验交给调用方；空库时 daachorse 也允许 build
        let ac = Self::build(words);
        Self {
            inner: ArcSwap::new(ac),
        }
    }

    fn build(words: Vec<String>) -> Arc<DoubleArrayAhoCorasick<usize>> {
        let mut seen = HashSet::new();
        let words: Vec<String> = words
            .into_iter()
            .map(|w| w.trim().to_string())
            .filter(|w| !w.is_empty() && seen.insert(w.clone()))
            .collect();

        // 构建是 CPU 密集 + 可能上百毫秒，必须放 spawn_blocking
        let ac = DoubleArrayAhoCorasickBuilder::new()
            .match_kind(MatchKind::LeftmostLongest)
            .build(words)
            .expect("敏感词自动机构建失败");
        Arc::new(ac)
    }

    /// 热更新：整体重建后原子换指针
    pub fn reload(&self, words: Vec<String>) {
        let new_ac = Self::build(words);
        self.inner.store(new_ac);
    }

    /// 检测：返回是否命中 + 命中的词（审计日志用）
    pub fn find_first<'a>(&self, text: &'a str) -> Option<&'a str> {
        let ac = self.inner.load();
        ac.leftmost_find_iter(text)
            .next()
            .map(|m| &text[m.start()..m.end()])
    }
}
