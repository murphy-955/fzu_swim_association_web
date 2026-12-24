use arc_swap::ArcSwap;
use daachorse::{DoubleArrayAhoCorasick, DoubleArrayAhoCorasickBuilder, MatchKind};
use std::sync::Arc;

pub struct SensitiveFilter {
    // ArcSwap 保证读路径无锁：load() 只解一次引用计数
    inner: ArcSwap<DoubleArrayAhoCorasick<usize>>,
}

impl SensitiveFilter {
    pub fn new(words: Vec<String>) -> Self {
        // 词库非空校验交给调用方；空库时 daachorse 也允许 build
        let ac = Self::build(words);
        Self {
            inner: ArcSwap::new(ac),
        }
    }

    fn build(words: Vec<String>) -> Arc<DoubleArrayAhoCorasick<usize>> {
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

    /// 打码：把所有命中区间替换成 '*'
    pub fn mask(&self, text: &str) -> String {
        let ac = self.inner.load();
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        for m in ac.leftmost_find_iter(text) {
            out.push_str(&text[last..m.start()]);
            out.push_str(&"*".repeat(m.end() - m.start()));
            last = m.end();
        }
        out.push_str(&text[last..]);
        out
    }
}
