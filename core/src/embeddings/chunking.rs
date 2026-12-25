/// Borrow overlapping windows measured in Unicode scalar values.
/// A final short window is emitted only when it adds new text.
pub fn chunks(text: &str, size: usize, overlap: usize) -> Vec<&str> {
    assert!(overlap < size, "overlap must be smaller than chunk size");
    if text.is_empty() {
        return Vec::new();
    }
    if text.len() <= size {
        return vec![text];
    }

    let step = size - overlap;
    if text.is_ascii() {
        let count = 1 + (text.len() - size).div_ceil(step);
        return (0..count)
            .map(|i| {
                let start = i * step;
                &text[start..(start + size).min(text.len())]
            })
            .collect();
    }

    let mut windows = Vec::with_capacity(text.len().div_ceil(step).min(65536));
    let mut start = 0;
    let mut next = advance(text, 0, step);
    let mut end = advance(text, next, overlap);
    loop {
        windows.push(&text[start..end]);
        if end == text.len() {
            return windows;
        }
        start = next;
        if overlap <= step {
            // The next two boundaries are both ahead of the current end.
            next = advance(text, end, step - overlap);
            end = advance(text, next, overlap);
        } else {
            // Advance independent cursors to avoid rescanning a large overlap.
            next = advance(text, start, step);
            end = advance(text, end, step);
        }
    }
}

fn advance(text: &str, mut start: usize, mut count: usize) -> usize {
    // A span of N bytes contains at most N characters. Count whole spans
    // using the standard library's vectorized UTF-8 counter.
    while count >= 32 {
        if count >= text.len() - start {
            return text.len();
        }
        let end = text.ceil_char_boundary(start + count);
        count -= text[start..end].chars().count();
        start = end;
    }
    text[start..]
        .char_indices()
        .nth(count)
        .map_or(text.len(), |(n, _)| start + n)
}
