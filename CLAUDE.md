# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rust で実装された Windows 向け自動クリックツール。TUI でクリック時刻を指定し、指定時刻にマウスクリックを自動実行する。

- **言語:** Rust
- **対象 OS:** Windows のみ
- **ビルド環境:** WSL でクロスコンパイルして Windows バイナリを作成

## Build Commands

```bash
# Windows向けクロスコンパイル（リリースビルド）
cargo build --release --target x86_64-pc-windows-gnu

# デバッグビルド
cargo build --target x86_64-pc-windows-gnu

# テスト実行（ホスト環境）
cargo test

# 単一テスト実行
cargo test <test_name>

# Lint
cargo clippy --target x86_64-pc-windows-gnu

# フォーマット
cargo fmt
cargo fmt -- --check
```

## Architecture

このプロジェクトはまだ初期段階（ソースコード未実装）。以下の設計方針に従うこと：

- **TUI:** ratatui 等を使用したターミナル UI でクリック時刻を指定
- **スケジューラ:** 指定時刻まで待機し、定刻にマウスクリックを発行
- **マウス制御:** Windows API（windows crate）を使用してクリック命令を送信
- **クロスコンパイル:** WSL 上で `x86_64-pc-windows-gnu` ターゲットを使用
