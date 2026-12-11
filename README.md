# cf-topic-finder

Mövzu qeydlərini (PDF) yüklə, çətinlik aralığını seç, Codeforces-dan həmin mövzuya uyğun məsələləri al.

## Quraşdırma

```bash
git clone <repo-linkin>
cd cf-topic-finder
pip install -r requirements.txt
```

Python 3.8+ lazımdır.

## İstifadə

```bash
# PDF-dən mövzunu avtomatik tap, 800-1200 arası 10 məsələ ver
python cf_finder.py notes.pdf --min 800 --max 1200 --count 10

# Tag-ları özün seç
python cf_finder.py --tags "binary search" "two pointers" --min 1100 --max 1500

# Artıq həll etdiklərini çıxar və nəticəni fayla yaz
python cf_finder.py notes.pdf --handle sənin_handle --out suallar.md

# Dəstəklənən tag-lar
python cf_finder.py --list-tags
```

## Necə işləyir

1. PDF-in mətni çıxarılır (`pypdf`).
2. Mətndə hər Codeforces tag-ı üçün açar sözlər (EN/AZ/RU) sayılır, ən çox rast gələn tag-lar seçilir.
3. Codeforces API-dən (`problemset.problems`) məsələlər çəkilir və 24 saat cache olunur.
4. Rating aralığına və tag-lara görə süzülür, uyğunluğu çox olanlar önə çıxır.

## Qeydlər

- Skan olunmuş (şəkil) PDF-lərdən mətn çıxmır, belə halda `--tags` istifadə et.
- `--top` ilə PDF-dən neçə tag götürüləcəyini dəyişə bilərsən.
- `KEYWORDS` lüğətinə `cf_finder.py` içində öz açar sözlərini əlavə edə bilərsən.
