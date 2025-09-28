use baby_step_giant_step::BabyStepGiantStep;
use num_bigint::BigUint;

/// テスト用の小さな例
fn small_example() {
    println!("=== 小さな例のテスト ===");
    // p = 23, g = 5 での例
    // 5^x ≡ 8 (mod 23) を解く
    
    let p = BigUint::from(23u32);
    let g = BigUint::from(5u32);
    let h = BigUint::from(8u32);
    
    let solver = BabyStepGiantStep::new(p.clone(), g.clone());
    
    println!("問題: {}^x ≡ {} (mod {})", g, h, p);
    
    if let Some(x) = solver.solve(&h, Some(&BigUint::from(22u32)), true) {
        println!("結果: x = {}", x);
        
        // 手動検証
        let verification = BabyStepGiantStep::mod_pow(&g, &x, &p);
        println!("検証: {}^{} = {} ≡ {} (mod {})", 
                 g, x, verification, verification, p);
    } else {
        println!("解が見つかりませんでした");
    }
    println!();
}

/// より大きな例
fn medium_example() {
    println!("=== 中規模な例のテスト ===");
    // より大きな素数での例
    let p = BigUint::from(1009u32); // 素数
    let g = BigUint::from(7u32);    // 生成元
    
    // 既知の離散対数を作成: x = 123 とする
    let x_known = BigUint::from(123u32);
    let h = BabyStepGiantStep::mod_pow(&g, &x_known, &p);
    
    println!("作成した問題: {}^{} ≡ {} (mod {})", g, x_known, h, p);
    println!("これを忘れたふりして、Baby-Step Giant-Stepで解きます...");
    
    let solver = BabyStepGiantStep::new(p.clone(), g.clone());
    
    if let Some(x_found) = solver.solve(&h, Some(&BigUint::from(1008u32)), true) {
        println!("発見した解: x = {}", x_found);
        println!("正解: x = {}", x_known);
        println!("一致: {}", x_found == x_known);
    } else {
        println!("解が見つかりませんでした");
    }
    println!();
}

/// GPTから提供されたテストケース
fn gpt_test_cases() {
    println!("=== GPT提供のテストケース ===");
    
    // テストケース1: k = 75 -> h = 91 (p=101, g=2)
    println!("テストケース1: k = 75 -> h = 91");
    let p = BigUint::from(101u32);
    let g = BigUint::from(2u32);
    let h = BigUint::from(91u32);
    let expected = BigUint::from(75u32);
    
    println!("問題: {}^x ≡ {} (mod {})", g, h, p);
    let solver = BabyStepGiantStep::new(p.clone(), g.clone());
    
    if let Some(x) = solver.solve(&h, Some(&BigUint::from(100u32)), true) {
        println!("発見した解: x = {} (期待値: {})", x, expected);
        println!("一致: {}", x == expected);
    }
    println!();
    
    // テストケース2: k = 99 -> h = 51 (p=101, g=2)
    println!("テストケース2: k = 99 -> h = 51");
    let h2 = BigUint::from(51u32);
    let expected2 = BigUint::from(99u32);
    
    println!("問題: {}^x ≡ {} (mod {})", g, h2, p);
    
    if let Some(x) = solver.solve(&h2, Some(&BigUint::from(100u32)), true) {
        println!("発見した解: x = {} (期待値: {})", x, expected2);
        println!("一致: {}", x == expected2);
    }
    println!();
}

fn main() {
    println!("🚀 Baby-Step Giant-Step アルゴリズムデモ");
    println!("離散対数問題: g^x ≡ h (mod p) の x を求める");
    println!();

    // アルゴリズムの説明
    println!("📋 アルゴリズムの概要:");
    println!("1. x = im + j として表現 (m = ⌈√n⌉)");
    println!("2. Baby Steps: g^j (j=0,1,...,m-1) を計算・保存");
    println!("3. Giant Steps: h*(g^(-m))^i を計算し、Baby Stepsとマッチング");
    println!("4. 計算量: O(√n) - 愚直解法のO(n)から大幅改善");
    println!();

    // 実行例
    small_example();
    medium_example();
    gpt_test_cases();

    println!("✨ Baby-Step Giant-Step実装完了！");
    println!("このアルゴリズムは楕円曲線暗号解析などで重要な役割を果たします。");
}