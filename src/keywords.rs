//! Codeforces tag -> keywords searched for in the notes (EN / AZ / RU).

pub const KEYWORDS: &[(&str, &[&str])] = &[
    ("dp", &["dynamic programming", "dinamik proqramlaşdırma", "dinamik programlama", "dp[", "memoization", "knapsack", "динамическое программирование"]),
    ("greedy", &["greedy", "tamah", "жадный"]),
    ("math", &["math", "riyaziyyat", "modulo", "modular", "arithmetic", "формул"]),
    ("number theory", &["number theory", "prime", "sieve", "gcd", "lcm", "divisor", "sadə ədəd", "bölən", "euler", "простое число"]),
    ("brute force", &["brute force", "brute-force", "exhaustive", "перебор"]),
    ("implementation", &["implementation", "simulation", "simulyasiya", "реализация"]),
    ("constructive algorithms", &["constructive", "construction"]),
    ("sortings", &["sorting", "sort(", "çeşidləmə", "сортировка", "merge sort", "quick sort"]),
    ("binary search", &["binary search", "binar axtarış", "lower_bound", "upper_bound", "бинарный поиск"]),
    ("two pointers", &["two pointers", "two-pointer", "sliding window", "iki göstərici", "два указателя"]),
    ("strings", &["string", "substring", "palindrome", "sətir", "строк", "prefix function", "kmp"]),
    ("hashing", &["hash", "rolling hash", "heş"]),
    ("data structures", &["data structure", "segment tree", "fenwick", "stack", "queue", "deque", "priority_queue", "set<", "map<", "heap", "sparse table", "stek", "növbə"]),
    ("dfs and similar", &["dfs", "bfs", "depth-first", "breadth-first", "depth first", "breadth first"]),
    ("graphs", &["graph", "qraf", "adjacency", "граф", "topological", "bipartite", "cycle detection"]),
    ("trees", &["tree", "ağac", "lca", "subtree", "дерев", "diameter"]),
    ("shortest paths", &["shortest path", "dijkstra", "bellman", "floyd", "ən qısa yol", "кратчайш"]),
    ("dsu", &["dsu", "union find", "union-find", "disjoint set"]),
    ("bitmasks", &["bitmask", "bit manipulation", "bitwise", "xor", "bit", "битов"]),
    ("combinatorics", &["combinatorics", "combination", "permutation", "binomial", "kombinatorika", "ncr", "комбинаторика"]),
    ("geometry", &["geometry", "convex hull", "cross product", "həndəsə", "геометрия"]),
    ("divide and conquer", &["divide and conquer", "divide-and-conquer"]),
    ("probabilities", &["probability", "expected value", "ehtimal"]),
    ("matrices", &["matrix exponentiation", "matrix", "matris"]),
    ("games", &["game theory", "nim", "sprague", "grundy", "oyun nəzəriyyəsi"]),
    ("interactive", &["interactive problem", "interaktiv"]),
    ("graph matchings", &["matching", "flow", "max flow", "bipartite matching"]),
    ("ternary search", &["ternary search"]),
    ("meet-in-the-middle", &["meet in the middle", "meet-in-the-middle"]),
];

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Count occurrences of `w` as a whole word (like regex `\bw\b`).
fn count_whole_word(text: &str, w: &str) -> usize {
    let mut count = 0;
    for (i, _) in text.match_indices(w) {
        let before = text[..i].chars().next_back();
        let after = text[i + w.len()..].chars().next();
        if !before.map_or(false, is_word_char) && !after.map_or(false, is_word_char) {
            count += 1;
        }
    }
    count
}

/// Returns (tag, score) for every tag found in the text, best first.
pub fn score_tags(text: &str) -> Vec<(String, usize)> {
    let text = text.to_lowercase();
    let mut scores: Vec<(String, usize)> = KEYWORDS
        .iter()
        .filter_map(|(tag, words)| {
            let total: usize = words
                .iter()
                .map(|w| {
                    let w = w.to_lowercase();
                    if w.chars().count() <= 3 {
                        count_whole_word(&text, &w)
                    } else {
                        text.matches(w.as_str()).count()
                    }
                })
                .sum();
            (total > 0).then(|| (tag.to_string(), total))
        })
        .collect();
    scores.sort_by(|a, b| b.1.cmp(&a.1));
    scores
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_topics_and_whole_words() {
        let s = score_tags("Binary search and binary search again. Two pointers. A bit of habit.");
        assert_eq!(s[0].0, "binary search");
        assert_eq!(s[0].1, 2);
        assert!(s.iter().any(|(t, _)| t == "two pointers"));
        // "bit" counted once as a whole word, not inside "habit"
        assert_eq!(s.iter().find(|(t, _)| t == "bitmasks").unwrap().1, 1);
    }

    #[test]
    fn empty_text_has_no_topics() {
        assert!(score_tags("hello world").is_empty());
    }
}
