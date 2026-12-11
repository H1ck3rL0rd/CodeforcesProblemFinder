#!/usr/bin/env python3
"""
cf-topic-finder: PDF (və ya .txt/.md) mövzusuna görə Codeforces məsələləri tapır.

İstifadə:
    python cf_finder.py notes.pdf --min 800 --max 1200 --count 10
    python cf_finder.py --tags dp greedy --min 1000 --max 1400
    python cf_finder.py notes.pdf --handle sənin_handle --out suallar.md
"""
import argparse
import json
import os
import random
import re
import sys
import time
import urllib.parse
import urllib.request

API_PROBLEMS = "https://codeforces.com/api/problemset.problems"
API_STATUS = "https://codeforces.com/api/user.status?handle={}"
CACHE_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), ".cf_cache.json")
CACHE_TTL = 24 * 3600  # 24 saat

# Codeforces tag -> PDF mətnində axtarılacaq açar sözlər (EN / AZ / RU)
KEYWORDS = {
    "dp": ["dynamic programming", "dinamik proqramlaşdırma", "dinamik programlama", "dp[", "memoization",
           "knapsack", "динамическое программирование"],
    "greedy": ["greedy", "tamah", "жадный"],
    "math": ["math", "riyaziyyat", "modulo", "modular", "arithmetic", "формул"],
    "number theory": ["number theory", "prime", "sieve", "gcd", "lcm", "divisor", "sadə ədəd", "bölən",
                      "euler", "простое число"],
    "brute force": ["brute force", "brute-force", "exhaustive", "перебор"],
    "implementation": ["implementation", "simulation", "simulyasiya", "реализация"],
    "constructive algorithms": ["constructive", "construction"],
    "sortings": ["sorting", "sort(", "çeşidləmə", "сортировка", "merge sort", "quick sort"],
    "binary search": ["binary search", "binar axtarış", "lower_bound", "upper_bound", "бинарный поиск"],
    "two pointers": ["two pointers", "two-pointer", "sliding window", "iki göstərici", "два указателя"],
    "strings": ["string", "substring", "palindrome", "sətir", "строк", "prefix function", "kmp"],
    "hashing": ["hash", "rolling hash", "heş"],
    "data structures": ["data structure", "segment tree", "fenwick", "stack", "queue", "deque",
                        "priority_queue", "set<", "map<", "heap", "sparse table", "stek", "növbə"],
    "dfs and similar": ["dfs", "bfs", "depth-first", "breadth-first", "depth first", "breadth first"],
    "graphs": ["graph", "qraf", "adjacency", "граф", "topological", "bipartite", "cycle detection"],
    "trees": ["tree", "ağac", "lca", "subtree", "дерев", "diameter"],
    "shortest paths": ["shortest path", "dijkstra", "bellman", "floyd", "ən qısa yol", "кратчайш"],
    "dsu": ["dsu", "union find", "union-find", "disjoint set"],
    "bitmasks": ["bitmask", "bit manipulation", "bitwise", "xor", "bit", "битов"],
    "combinatorics": ["combinatorics", "combination", "permutation", "binomial", "kombinatorika", "nCr",
                      "комбинаторика"],
    "geometry": ["geometry", "convex hull", "cross product", "həndəsə", "геометрия"],
    "divide and conquer": ["divide and conquer", "divide-and-conquer"],
    "probabilities": ["probability", "expected value", "ehtimal"],
    "matrices": ["matrix exponentiation", "matrix", "matris"],
    "games": ["game theory", "nim", "sprague", "grundy", "oyun nəzəriyyəsi"],
    "interactive": ["interactive problem", "interaktiv"],
    "graph matchings": ["matching", "flow", "max flow", "bipartite matching"],
    "ternary search": ["ternary search"],
    "meet-in-the-middle": ["meet in the middle", "meet-in-the-middle"],
}


def extract_text(path):
    ext = os.path.splitext(path)[1].lower()
    if ext == ".pdf":
        try:
            from pypdf import PdfReader
        except ImportError:
            sys.exit("pypdf lazımdır: pip install pypdf")
        reader = PdfReader(path)
        return "\n".join((page.extract_text() or "") for page in reader.pages)
    with open(path, "r", encoding="utf-8", errors="ignore") as f:
        return f.read()


def score_tags(text):
    text = text.lower()
    scores = {}
    for tag, words in KEYWORDS.items():
        total = 0
        for w in words:
            w = w.lower()
            if len(w) <= 3:  # qısa sözlər üçün tam söz axtar (məs. "bit", "dsu")
                total += len(re.findall(r"\b" + re.escape(w) + r"\b", text))
            else:
                total += text.count(w)
        if total:
            scores[tag] = total
    return dict(sorted(scores.items(), key=lambda x: -x[1]))


def http_get_json(url):
    req = urllib.request.Request(url, headers={"User-Agent": "cf-topic-finder/1.0"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.loads(r.read().decode("utf-8"))


def load_problems(refresh=False):
    if not refresh and os.path.exists(CACHE_FILE):
        try:
            with open(CACHE_FILE, "r", encoding="utf-8") as f:
                cache = json.load(f)
            if time.time() - cache["time"] < CACHE_TTL:
                return cache["problems"]
        except Exception:
            pass
    print("Codeforces-dan məsələlər yüklənir...", file=sys.stderr)
    data = http_get_json(API_PROBLEMS)
    if data.get("status") != "OK":
        sys.exit("Codeforces API xətası: " + str(data.get("comment")))
    stats = {(s["contestId"], s["index"]): s.get("solvedCount", 0)
             for s in data["result"]["problemStatistics"]}
    problems = []
    for p in data["result"]["problems"]:
        if "rating" not in p or "contestId" not in p:
            continue
        problems.append({
            "id": f'{p["contestId"]}{p["index"]}',
            "contestId": p["contestId"],
            "index": p["index"],
            "name": p["name"],
            "rating": p["rating"],
            "tags": p.get("tags", []),
            "solved": stats.get((p["contestId"], p["index"]), 0),
        })
    with open(CACHE_FILE, "w", encoding="utf-8") as f:
        json.dump({"time": time.time(), "problems": problems}, f)
    return problems


def solved_by(handle):
    try:
        data = http_get_json(API_STATUS.format(urllib.parse.quote(handle)))
    except Exception as e:
        print(f"Handle yoxlanmadı ({e}), həll olunanlar süzülmür.", file=sys.stderr)
        return set()
    if data.get("status") != "OK":
        print("Handle tapılmadı, həll olunanlar süzülmür.", file=sys.stderr)
        return set()
    return {f'{s["problem"]["contestId"]}{s["problem"]["index"]}'
            for s in data["result"] if s.get("verdict") == "OK" and "contestId" in s["problem"]}


def url(p):
    return f'https://codeforces.com/problemset/problem/{p["contestId"]}/{p["index"]}'


def main():
    ap = argparse.ArgumentParser(description="PDF mövzusuna görə Codeforces məsələləri tap")
    ap.add_argument("file", nargs="?", help="PDF / txt / md faylı (mövzu qeydləri)")
    ap.add_argument("--tags", nargs="+", help="PDF əvəzinə tag-ları əl ilə yaz (məs. dp greedy)")
    ap.add_argument("--min", type=int, default=800, help="minimum rating (default 800)")
    ap.add_argument("--max", type=int, default=1200, help="maksimum rating (default 1200)")
    ap.add_argument("--count", type=int, default=10, help="neçə məsələ (default 10)")
    ap.add_argument("--top", type=int, default=3, help="PDF-dən ən çox rast gələn neçə tag götürülsün")
    ap.add_argument("--handle", help="Codeforces handle-ın: artıq həll etdiklərini çıxarır")
    ap.add_argument("--out", help="nəticəni markdown faylına yaz")
    ap.add_argument("--refresh", action="store_true", help="cache-i yenilə")
    ap.add_argument("--list-tags", action="store_true", help="dəstəklənən tag-ları göstər")
    args = ap.parse_args()

    if args.list_tags:
        print("\n".join(KEYWORDS))
        return

    if args.tags:
        chosen = [t.lower() for t in args.tags]
    elif args.file:
        scores = score_tags(extract_text(args.file))
        if not scores:
            sys.exit("PDF-də tanınan mövzu tapılmadı. --tags ilə əl ilə yaz.")
        print("PDF-də tapılan mövzular:")
        for t, s in list(scores.items())[:8]:
            print(f"  {t}: {s}")
        chosen = list(scores)[: args.top]
    else:
        ap.error("fayl və ya --tags lazımdır")

    print(f"\nSeçilmiş tag-lar: {', '.join(chosen)}")
    print(f"Çətinlik: {args.min}-{args.max}\n")

    problems = load_problems(args.refresh)
    done = solved_by(args.handle) if args.handle else set()

    pool = []
    for p in problems:
        if not (args.min <= p["rating"] <= args.max) or p["id"] in done:
            continue
        match = sum(1 for t in chosen if t in p["tags"])
        if match:
            pool.append((match, p))

    if not pool:
        sys.exit("Uyğun məsələ tapılmadı. Rating aralığını genişlət.")

    random.shuffle(pool)
    pool.sort(key=lambda x: -x[0])  # çox tag uyğunluğu olanlar öndə, qalanı təsadüfi
    picked = [p for _, p in pool[: args.count]]

    lines = []
    for i, p in enumerate(picked, 1):
        lines.append(f'{i}. [{p["id"]} - {p["name"]}]({url(p)}) | rating {p["rating"]} | '
                     f'{", ".join(p["tags"])} | həll edən: {p["solved"]}')
    print("\n".join(lines))

    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(f"# Codeforces məşq siyahısı\n\nTag-lar: {', '.join(chosen)}  \n"
                    f"Rating: {args.min}-{args.max}\n\n" + "\n".join(lines) + "\n")
        print(f"\nYazıldı: {args.out}")


if __name__ == "__main__":
    main()
