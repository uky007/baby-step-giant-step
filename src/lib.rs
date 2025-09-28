use std::collections::HashMap;
use num_bigint::BigUint;
use num_traits::{Zero, One, ToPrimitive};

/// Baby-Step Giant-Step アルゴリズムによる離散対数計算
/// g^x ≡ h (mod p) の x を求める
pub struct BabyStepGiantStep {
    pub p: BigUint,  // 素数（モジュラス）
    pub g: BigUint,  // 生成元
}

impl BabyStepGiantStep {
    /// 新しいインスタンスを作成
    pub fn new(p: BigUint, g: BigUint) -> Self {
        Self { p, g }
    }

    /// モジュラー冪乗計算: base^exp mod m
    pub fn mod_pow(base: &BigUint, exp: &BigUint, m: &BigUint) -> BigUint {
        base.modpow(exp, m)
    }

    /// モジュラー逆元計算: a^(-1) mod m
    fn mod_inverse(a: &BigUint, m: &BigUint) -> Option<BigUint> {
        // 拡張ユークリッド互除法
        fn extended_gcd(a: &BigUint, b: &BigUint) -> (BigUint, i64, i64) {
            if b.is_zero() {
                (a.clone(), 1, 0)
            } else {
                let (g, x, y) = extended_gcd(b, &(a % b));
                (g, y, x - (a / b).to_i64().unwrap_or(0) * y)
            }
        }

        let (gcd, x, _) = extended_gcd(a, m);
        if gcd == BigUint::one() {
            let result = if x < 0 {
                m - BigUint::from((-x) as u64)
            } else {
                BigUint::from(x as u64)
            };
            Some(result % m)
        } else {
            None
        }
    }

    /// Baby-Step Giant-Step アルゴリズム実行
    /// g^x ≡ h (mod p) の x を求める
    /// n: 群の位数（上限）
    /// verbose: 詳細ログの出力
    pub fn solve(&self, h: &BigUint, n: Option<&BigUint>, verbose: bool) -> Option<BigUint> {
        let order = n.unwrap_or(&self.p).clone();
        
        // m = ⌈√n⌉ を計算
        let m_float = (order.to_f64()?.sqrt().ceil()) as u64;
        let m = BigUint::from(m_float);

        if verbose {
            println!("群の位数: {}", order);
            println!("m = ⌈√n⌉ = {}", m);
            println!("Baby steps: {} 個計算", m);
        }

        // Baby Steps: g^j を計算してハッシュテーブルに保存
        let mut baby_steps: HashMap<BigUint, BigUint> = HashMap::new();
        let mut current = BigUint::one(); // g^0 = 1

        for j in 0u64..m.to_u64()? {
            baby_steps.insert(current.clone(), BigUint::from(j));
            if j < m.to_u64()? - 1 {
                current = (&current * &self.g) % &self.p;
            }
        }

        if verbose {
            println!("Baby steps完了: {} 個のエントリを保存", baby_steps.len());
        }

        // γ = g^(-m) を計算
        let g_m = Self::mod_pow(&self.g, &m, &self.p);
        let gamma = Self::mod_inverse(&g_m, &self.p)?;
        
        if verbose {
            println!("γ = g^(-{}) = {} (mod {})", m, gamma, self.p);
        }

        // Giant Steps: h * γ^i を計算して baby_steps で検索
        let mut y = h.clone();
        
        for i in 0u64..m.to_u64()? {
            if let Some(j) = baby_steps.get(&y) {
                let x = &m * BigUint::from(i) + j;
                if verbose {
                    println!("解発見！ i={}, j={}", i, j);
                    println!("x = {}*{} + {} = {}", m, i, j, x);
                }
                
                // 検証
                let verification = Self::mod_pow(&self.g, &x, &self.p);
                if verification == *h {
                    if verbose {
                        println!("検証成功: {}^{} ≡ {} (mod {})", self.g, x, h, self.p);
                    }
                    return Some(x);
                } else if verbose {
                    println!("検証失敗: {}^{} ≡ {} ≠ {} (mod {})", 
                             self.g, x, verification, h, self.p);
                }
            }
            
            if i < m.to_u64()? - 1 {
                y = (&y * &gamma) % &self.p;
            }
            
            if verbose && i % 1000 == 0 && i > 0 {
                println!("Giant step進捗: {}/{}", i, m);
            }
        }

        if verbose {
            println!("解が見つかりませんでした");
        }
        None
    }

    /// 簡単なsolveメソッド（verboseなし）
    pub fn solve_quiet(&self, h: &BigUint, n: Option<&BigUint>) -> Option<BigUint> {
        self.solve(h, n, false)
    }
}