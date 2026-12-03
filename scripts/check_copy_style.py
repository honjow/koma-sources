#!/usr/bin/env python3
"""Enforce encyclopedic copy style and anti-template invariants across all Koma sources."""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from collections import defaultdict
from pathlib import Path

REQUIRED_LOCALES = ("zh-Hans", "zh-Hant", "en", "ja", "ko")

ALLOWED_EXCLAMATION_QUESTION_BRANDS = (
    "acosta!",
    "Anime! Anime!",
    "Are We Heroes Yet? A Tale of the Secret Shop",
    "Check, Please!",
    "COMIC OGYAAA!!",
    "Dropkick on My Devil!",
    "GANMA!",
    "Housepets!",
    "Jump Rookie!",
    "Shonen Jump+!",
    "Tu sais quoi ?",
    "Viva Intensamente!",
    "Yahoo!",
)

STORY_PROSE_ZH_RE = re.compile(
    r"(?:画成|畫成|画进|畫進|画下|畫下|过起日子|過起日子|鸡飞狗跳|雞飛狗跳|"
    r"闹剧|鬧劇|走一程|带读者|帶讀者|入戏|入戲|翻个面|翻個面|聊起|轮番|輪番|"
    r"添乱|添亂|讳莫如深|諱莫如深|一点点浮现|一點點浮現|各自出镜|各自出鏡|"
    r"正经地|正經地|一本正经|一本正經|煞有其事|郑重其事|鄭重其事|"
    r"抢了主角|搶了主角|上演|谱写|譜寫|碰撞出|擦出火花|还在打磨|還在打磨|"
    r"从[^，。]{1,16}到[^，。]{1,16}|從[^，。]{1,16}到[^，。]{1,16}|"
    r"一边[^，。]{1,12}一边|一邊[^，。]{1,12}一邊|想[^，。]{1,10}就)"
)

INVERTED_HOOK_ZH_RE = re.compile(
    r"^(?:当|當|如果|若|在)[^，。]{1,18}(?:里|裡|中|时|時|后|後)[，,]|"
    r"(?:却|卻)(?:被|把|让|讓)[^，。]{1,18}(?:错当|誤認|卷入|捲入)"
)

BOILERPLATE_ZH_RE = re.compile(
    r"(?:支持阅读|支持閱讀|支持浏览|支持瀏覽|支持搜索|支持筛选|支持篩選|支持按|"
    r"公开发布的章节|公開發布的章節|公开的章节|公開的章節|公开的正文|公開的正文|"
    r"公开话会轮换|公開話數會輪換|可供访客阅读的公开|可讀對訪客開放的|"
    r"可读原站|可讀原站|随章节追更|隨章節追更|按话追更|按話追更|"
    r"以原站规则为准|以原站規則為準|依原站|在这里|在這裡|"
    r"免费阅读|免費閱讀|免费观看|免費觀看|免费提供|免費提供|免费连载|免費連載|"
    r"全网最快|全網最快|海量高清|一网打尽|一網打盡)"
)

WEAK_START_ZH_RE = re.compile(
    r"^(?:除|除了|除卻|既有|既|把|将|將|让|讓|随|隨|随着|隨著|当|當|先|刚|剛|"
    r"一边|一邊|以[^，。]{1,28}为主[，,。]|以為主|收录|收錄|提供|包含|涵盖|涵蓋|这是|這是|这里|這裏|"
    r"(?:英文|英语|英語|西班牙语|西班牙語|日语|日語|中文|繁体中文|繁體中文|简体中文|簡體中文)"
    r"(?:成人)?漫画(?:与[^，。]+|與[^，。]+)?网站[，,])"
)

BOILERPLATE_EN_RE = re.compile(
    r"(?i)(?:publicly available chapters|follow updates chapter by chapter|"
    r"supports browsing|supports reading|supports searching|"
    r"turns .{1,40} into (?:a |an )?(?:web)?comic)"
)

ELLIPSIS_RE = re.compile(r"……|\.\.\.")
QUOTED_SPAN_RE = re.compile(r"《[^》]*》|「[^」]*」|『[^』]*』|“[^”]*”|\"[^\"]*\"")
WEBSITE_OPEN_RE = re.compile(r"是[^，。]{0,18}网站")

FAMILY_PREFIXES = (
    "globalcomix-",
    "comicfury-",
    "namicomi-",
    "webtoons-",
    "mangadex",
    "mangapark",
    "xkcd-",
)


def family_key(crate_dir: str) -> str:
    for prefix in FAMILY_PREFIXES:
        if crate_dir.startswith(prefix):
            return prefix.rstrip("-")
    return crate_dir


def strip_titles_and_brands(text: str) -> str:
    cleaned = QUOTED_SPAN_RE.sub(" ", text)
    for brand in ALLOWED_EXCLAMATION_QUESTION_BRANDS:
        cleaned = cleaned.replace(brand, " ")
    return cleaned


def validate_single_source(src_dir: Path) -> tuple[list[str], str]:
    errors: list[str] = []
    name = src_dir.name
    meta_path = src_dir / "metadata.json"
    if not meta_path.is_file():
        return [f"{name}: missing metadata.json"], ""

    try:
        meta = json.loads(meta_path.read_text(encoding="utf-8"))
    except Exception as exc:
        return [f"{name}: invalid JSON in metadata.json ({exc})"], ""

    messages = meta.get("localization", {}).get("messages", {}).get("source.description")
    if not isinstance(messages, dict):
        return [f"{name}: missing localization.messages['source.description']"], ""

    for loc in REQUIRED_LOCALES:
        val = messages.get(loc)
        if not isinstance(val, str) or not val.strip():
            errors.append(f"{name}: empty or missing locale '{loc}' in source.description")
        elif '"' in val:
            errors.append(f"{name} [{loc}]: ASCII double quote '\"' breaks SDK JSON macro; use curved quotes or parentheses")

    zh_hans = (messages.get("zh-Hans") or "").strip()
    zh_hant = (messages.get("zh-Hant") or "").strip()
    en = (messages.get("en") or "").strip()

    # Cross-field parity inside metadata.json
    for field_name, container in (
        ("localizedDescriptions", meta.get("localizedDescriptions")),
        ("presentation.texts.description", meta.get("presentation", {}).get("texts", {}).get("description")),
    ):
        if isinstance(container, dict):
            for loc in REQUIRED_LOCALES:
                if loc in container and container[loc] != messages.get(loc):
                    errors.append(f"{name}: {field_name}[{loc}] out of sync with localization.messages")

    # Length bounds
    if zh_hans and not (16 <= len(zh_hans) <= 150):
        errors.append(f"{name}: zh-Hans length {len(zh_hans)} out of bounds [16, 150]")
    if zh_hant and not (16 <= len(zh_hant) <= 150):
        errors.append(f"{name}: zh-Hant length {len(zh_hant)} out of bounds [16, 150]")
    if en and not (25 <= len(en) <= 450):
        errors.append(f"{name}: en length {len(en)} out of bounds [25, 450]")

    # Style checks on zh-Hans and zh-Hant
    for loc, txt in (("zh-Hans", zh_hans), ("zh-Hant", zh_hant)):
        if not txt:
            continue
        if ELLIPSIS_RE.search(txt):
            errors.append(f"{name} [{loc}]: ellipsis not allowed: {txt}")
        outside = strip_titles_and_brands(txt)
        if re.search(r"[？?！!]", outside):
            errors.append(f"{name} [{loc}]: rhetorical '?' or '!' outside title/brand: {txt}")
        if STORY_PROSE_ZH_RE.search(outside):
            errors.append(f"{name} [{loc}]: story/dramatic prose forbidden: {txt}")
        if INVERTED_HOOK_ZH_RE.search(outside):
            errors.append(f"{name} [{loc}]: inverted story hook opening forbidden: {txt}")
        if BOILERPLATE_ZH_RE.search(txt):
            errors.append(f"{name} [{loc}]: boilerplate capability/promo phrase forbidden: {txt}")
        if WEAK_START_ZH_RE.search(txt):
            errors.append(f"{name} [{loc}]: subjectless or weak opening forbidden: {txt}")

    # Style checks on English
    if en:
        if ELLIPSIS_RE.search(en):
            errors.append(f"{name} [en]: ellipsis not allowed: {en}")
        outside_en = strip_titles_and_brands(en)
        if re.search(r"[?!]", outside_en):
            errors.append(f"{name} [en]: rhetorical '?' or '!' outside title/brand: {en}")
        if BOILERPLATE_EN_RE.search(en):
            errors.append(f"{name} [en]: boilerplate/story phrase forbidden: {en}")

    # README ## 书源简介 and Rust description string check
    readme_path = src_dir / "README.md"
    if readme_path.is_file():
        readme_txt = readme_path.read_text(encoding="utf-8")
        if "## 书源简介" in readme_txt:
            section = readme_txt.split("## 书源简介", 1)[1].split("\n## ", 1)[0].strip().splitlines()
            summary_lines = [line.strip() for line in section if line.strip() and not line.strip().startswith("#")]
            if summary_lines:
                first_para = summary_lines[0]
                if BOILERPLATE_ZH_RE.search(first_para) or "……" in first_para:
                    errors.append(f"{name}: README.md ## 书源简介 contains forbidden boilerplate or ellipsis")
                elif STORY_PROSE_ZH_RE.search(strip_titles_and_brands(first_para)):
                    errors.append(f"{name}: README.md ## 书源简介 contains story prose")

    src_rs_dir = src_dir / "src"
    if src_rs_dir.is_dir():
        source_desc_re = re.compile(
            r'(?:SourceInfo\s*\{[\s\S]{0,400}?\bdescription\s*:\s*|'
            r'const\s+DESCRIPTION\s*:\s*&str\s*=\s*|'
            r'SOURCE_INFO\s*:\s*[^=]*=\s*info\s*\(\s*"(?:[^"\\]|\\.)*"\s*,\s*"(?:[^"\\]|\\.)*"\s*,\s*)'
            r'"((?:[^"\\]|\\.)*)"'
        )
        for rs_file in src_rs_dir.rglob("*.rs"):
            rs_txt = rs_file.read_text(encoding="utf-8")
            for m in source_desc_re.finditer(rs_txt):
                val = m.group(1)
                if BOILERPLATE_ZH_RE.search(val) or BOILERPLATE_EN_RE.search(val) or "……" in val:
                    errors.append(f"{name}: {rs_file.name} source description string contains forbidden boilerplate")

    return errors, zh_hans


def check_catalog_diversity(zh_by_dir: dict[str, str]) -> list[str]:
    errors: list[str] = []
    tail_families: dict[str, set[str]] = defaultdict(set)
    website_open_families: set[str] = set()

    for crate_dir, zh in zh_by_dir.items():
        if not zh:
            continue
        fam = family_key(crate_dir)
        last_clause = re.split(r"[，。；]", zh.rstrip("。"))[-1].strip()
        if len(last_clause) >= 6:
            tail_families[last_clause].add(fam)
        first_clause = zh.split("，", 1)[0]
        if WEBSITE_OPEN_RE.search(first_clause):
            website_open_families.add(fam)

    for tail, fams in sorted(tail_families.items()):
        if len(fams) >= 5:
            errors.append(f"Cross-catalog tail repetition ({len(fams)} families >= 5): '{tail}'")

    if len(website_open_families) > 15:
        errors.append(
            f"Cross-catalog '是...网站' opening template too frequent: {len(website_open_families)} families (> 15)"
        )

    return errors


def workspace_source_dirs(repo_root: Path) -> list[Path]:
    cargo = tomllib.loads((repo_root / "Cargo.toml").read_text(encoding="utf-8"))
    members = cargo.get("workspace", {}).get("members", [])
    return [
        repo_root / m
        for m in members
        if m.startswith("sources/") and m != "sources/example-demo"
    ]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", type=Path, default=Path(__file__).resolve().parent.parent)
    parser.add_argument("--source-dir", type=Path, help="Validate only one source directory (skip cross-catalog stats)")
    args = parser.parse_args()

    all_errors: list[str] = []
    if args.source_dir:
        errs, _ = validate_single_source(args.source_dir)
        all_errors.extend(errs)
    else:
        src_dirs = workspace_source_dirs(args.repo_root)
        zh_by_dir: dict[str, str] = {}
        for src_dir in src_dirs:
            errs, zh = validate_single_source(src_dir)
            all_errors.extend(errs)
            zh_by_dir[src_dir.name] = zh
        all_errors.extend(check_catalog_diversity(zh_by_dir))

    if all_errors:
        print(f"Copy style check FAILED with {len(all_errors)} issue(s):", file=sys.stderr)
        for err in all_errors[:120]:
            print(f"  - {err}", file=sys.stderr)
        if len(all_errors) > 120:
            print(f"  ... and {len(all_errors) - 120} more", file=sys.stderr)
        return 1

    scope = args.source_dir.name if args.source_dir else f"{len(workspace_source_dirs(args.repo_root))} production sources"
    print(f"Copy style check PASSED for {scope}.", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
