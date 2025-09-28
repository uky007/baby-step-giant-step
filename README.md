# Baby-Step Giant-Step Algorithm in Rust

🚀 **離散対数問題を効率的に解くBaby-Step Giant-Stepアルゴリズムの完全なRust実装**

## 概要

Baby-Step Giant-Step（BSGS）アルゴリズムは、離散対数問題 **g^x ≡ h (mod p)** の **x** を効率的に求めるアルゴリズムです。愚直な方法のO(n)から大幅に改善されたO(√n)の計算量を実現します。

### アルゴリズムの原理

1. **分割統治**: x = im + j として表現（m = ⌈√n⌉）
2. **Baby Steps**: g^j (j=0,1,...,m-1) を計算・ハッシュテーブルに保存
3. **Giant Steps**: h*(g^(-m))^i を計算し、Baby Stepsとマッチング
4. **解の発見**: マッチした場合、x = im + j が解

## 特徴

- ✅ **高性能**: O(√n) 時間計算量、O(√n) 空間計算量
- ✅ **完全実装**: モジュラー冪乗、逆元計算を含む完全な実装
- ✅ **包括的テスト**: 8つの詳細なテストケース
- ✅ **自動検証**: すべての解に対して g^x ≡ h (mod p) を自動検証
- ✅ **詳細ログ**: verboseモードで計算過程を詳細表示

## インストール・実行

### 前提条件
```bash
# Rustのインストール（未インストールの場合）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### クローン・ビルド
```bash
git clone https://github.com/uky007/Peregrine_attack.git
cd Peregrine_attack/baby-step-giant-step
cargo build
```

### 実行方法

#### 1. すべてのテストを実行
```bash
cargo test
```

#### 2. 詳細なデモを実行
```bash
cargo run --bin demo
```

#### 3. 使い方を表示
```bash
cargo run
```

## テストケース

### 基本テストケース

1. **小規模例**: p=23, g=5, h=8 → x=6
2. **中規模例**: p=1009, g=7, x=123（既知解での逆算テスト）
3. **GPTテストケース1**: p=101, g=2, h=91 → x=75
4. **GPTテストケース2**: p=101, g=2, h=51 → x=99

### エッジケース

- **x=0**: g^0 ≡ 1 (mod p)
- **x=1**: g^1 ≡ g (mod p)  
- **解なし**: 生成元でない場合の挙動テスト

### 実行結果例

```
running 8 tests
test tests::test_edge_case_x_zero ... ok
test tests::test_mod_pow ... ok
test tests::test_gpt_case_99_51 ... ok
test tests::test_edge_case_x_one ... ok
test tests::test_gpt_case_75_91 ... ok
test tests::test_no_solution_case ... ok
test tests::test_medium_example ... ok
test tests::test_small_example ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## API仕様

### BabyStepGiantStep構造体

```rust
pub struct BabyStepGiantStep {
    pub p: BigUint,  // 素数（モジュラス）
    pub g: BigUint,  // 生成元
}
```

### 主要メソッド

#### コンストラクタ
```rust
pub fn new(p: BigUint, g: BigUint) -> Self
```

#### 離散対数計算（詳細ログ付き）
```rust
pub fn solve(&self, h: &BigUint, n: Option<&BigUint>, verbose: bool) -> Option<BigUint>
```

#### 離散対数計算（簡易版）
```rust
pub fn solve_quiet(&self, h: &BigUint, n: Option<&BigUint>) -> Option<BigUint>
```

#### モジュラー冪乗計算
```rust
pub fn mod_pow(base: &BigUint, exp: &BigUint, m: &BigUint) -> BigUint
```

## 使用例

```rust
use baby_step_giant_step::BabyStepGiantStep;
use num_bigint::BigUint;

// 問題設定: 5^x ≡ 8 (mod 23) を解く
let p = BigUint::from(23u32);
let g = BigUint::from(5u32);
let h = BigUint::from(8u32);

// ソルバーを作成
let solver = BabyStepGiantStep::new(p.clone(), g.clone());

// 解を求める（詳細ログ付き）
if let Some(x) = solver.solve(&h, Some(&BigUint::from(22u32)), true) {
    println!("解: x = {}", x);  // 出力: 解: x = 6
    
    // 検証
    let verification = BabyStepGiantStep::mod_pow(&g, &x, &p);
    println!("検証: {}^{} ≡ {} (mod {})", g, x, verification, p);
} else {
    println!("解が見つかりませんでした");
}
```

## プロジェクト構造

```
baby-step-giant-step/
├── Cargo.toml          # 依存関係とプロジェクト設定
├── README.md           # このファイル
└── src/
    ├── lib.rs          # コアアルゴリズム実装
    ├── main.rs         # テストケース定義
    └── bin/
        └── demo.rs     # 詳細なデモプログラム
```

## 依存関係

```toml
[dependencies]
num-bigint = "0.4"
num-traits = "0.2"
```

## アルゴリズムの詳細

### 計算量分析

- **時間計算量**: O(√n)
  - Baby Steps: O(√n) 回の乗算
  - Giant Steps: 最大 O(√n) 回のハッシュ検索
- **空間計算量**: O(√n)
  - ハッシュテーブルに √n 個のエントリを保存

### 数学的背景

離散対数問題は多くの暗号システムの安全性の基盤となっている計算困難問題です：

- **RSA暗号**: 素因数分解問題
- **楕円曲線暗号**: 楕円曲線上の離散対数問題
- **Diffie-Hellman鍵交換**: 有限体上の離散対数問題

Baby-Step Giant-Stepは、これらの問題を効率的に解くための重要なアルゴリズムの一つです。

### 実装のポイント

1. **大整数演算**: `num-bigint`クレートによる任意精度整数演算
2. **モジュラー逆元**: 拡張ユークリッド互除法による実装
3. **効率的検索**: `HashMap`による高速な値検索
4. **エラーハンドリング**: 解が存在しない場合の適切な処理

## 応用分野

- **暗号解析**: RSA, ECC等の暗号システムの安全性評価
- **数論研究**: 離散対数問題の理論的研究
- **コンピュータセキュリティ**: 暗号強度の測定
- **教育**: 暗号理論・計算数学の学習教材

## ライセンス

このプロジェクトはMITライセンスの下で公開されています。詳細は`LICENSE`ファイルをご覧ください。

## 貢献

プルリクエスト、イシューの報告、改善提案を歓迎します！

## 関連研究

このプロジェクトは[Peregrine Attack](https://github.com/uky007/Peregrine_attack)研究プロジェクトの一部として開発されました。格子ベース暗号に対するPeregrine攻撃の実装と併せてご覧ください。

---

**作成者**: [uky007](https://github.com/uky007)  
**作成日**: 2025年9月28日