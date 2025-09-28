use baby_step_giant_step::BabyStepGiantStep;
use num_bigint::BigUint;
use num_traits::{Zero, One};

fn main() {
    println!("🚀 Baby-Step Giant-Step アルゴリズム");
    println!("テストを実行するには: cargo test");
    println!("詳細なデモを見るには: cargo run --bin demo");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_example() {
        let p = BigUint::from(23u32);
        let g = BigUint::from(5u32);
        let h = BigUint::from(8u32);
        
        let solver = BabyStepGiantStep::new(p.clone(), g.clone());
        let result = solver.solve_quiet(&h, Some(&BigUint::from(22u32)));
        
        assert!(result.is_some(), "解が見つからない");
        let x = result.unwrap();
        
        let verification = BabyStepGiantStep::mod_pow(&g, &x, &p);
        assert_eq!(verification, h, "検証失敗");
        assert_eq!(x, BigUint::from(6u32), "期待される解と異なる");
    }

    #[test] 
    fn test_medium_example() {
        let p = BigUint::from(1009u32);
        let g = BigUint::from(7u32);
        let x_known = BigUint::from(123u32);
        let h = BabyStepGiantStep::mod_pow(&g, &x_known, &p);
        
        let solver = BabyStepGiantStep::new(p.clone(), g.clone());
        let result = solver.solve_quiet(&h, Some(&BigUint::from(1008u32)));
        
        assert!(result.is_some(), "解が見つからない");
        let x_found = result.unwrap();
        
        let verification = BabyStepGiantStep::mod_pow(&g, &x_found, &p);
        assert_eq!(verification, h, "検証失敗");
        assert_eq!(x_found, x_known, "期待される解と異なる");
    }

    #[test]
    fn test_gpt_case_75_91() {
        let p = BigUint::from(101u32);
        let g = BigUint::from(2u32);
        let h = BigUint::from(91u32);
        let expected = BigUint::from(75u32);
        
        let solver = BabyStepGiantStep::new(p.clone(), g.clone());
        let result = solver.solve_quiet(&h, Some(&BigUint::from(100u32)));
        
        assert!(result.is_some(), "解が見つからない");
        let x = result.unwrap();
        
        let verification = BabyStepGiantStep::mod_pow(&g, &x, &p);
        assert_eq!(verification, h, "検証失敗");
        assert_eq!(x, expected, "期待される解と異なる");
    }

    #[test]
    fn test_gpt_case_99_51() {
        let p = BigUint::from(101u32);
        let g = BigUint::from(2u32);
        let h = BigUint::from(51u32);
        let expected = BigUint::from(99u32);
        
        let solver = BabyStepGiantStep::new(p.clone(), g.clone());
        let result = solver.solve_quiet(&h, Some(&BigUint::from(100u32)));
        
        assert!(result.is_some(), "解が見つからない");
        let x = result.unwrap();
        
        let verification = BabyStepGiantStep::mod_pow(&g, &x, &p);
        assert_eq!(verification, h, "検証失敗");
        assert_eq!(x, expected, "期待される解と異なる");
    }

    #[test]
    fn test_mod_pow() {
        let base = BigUint::from(5u32);
        let exp = BigUint::from(6u32);
        let m = BigUint::from(23u32);
        
        let result = BabyStepGiantStep::mod_pow(&base, &exp, &m);
        assert_eq!(result, BigUint::from(8u32));
    }

    #[test]
    fn test_no_solution_case() {
        let p = BigUint::from(7u32);
        let g = BigUint::from(4u32);
        let h = BigUint::from(3u32);
        
        let solver = BabyStepGiantStep::new(p, g);
        let result = solver.solve_quiet(&h, Some(&BigUint::from(6u32)));
        
        assert!(result.is_none(), "解が見つかってしまった（予期しない）");
    }

    #[test]
    fn test_edge_case_x_zero() {
        let p = BigUint::from(23u32);
        let g = BigUint::from(5u32);
        let h = BigUint::from(1u32);
        
        let solver = BabyStepGiantStep::new(p, g);
        let result = solver.solve_quiet(&h, Some(&BigUint::from(22u32)));
        
        assert!(result.is_some(), "x=0の解が見つからない");
        let x = result.unwrap();
        assert_eq!(x, BigUint::zero(), "x=0が期待されるが異なる値");
    }

    #[test]
    fn test_edge_case_x_one() {
        let p = BigUint::from(23u32);
        let g = BigUint::from(5u32);
        let h = g.clone();
        
        let solver = BabyStepGiantStep::new(p, g);
        let result = solver.solve_quiet(&h, Some(&BigUint::from(22u32)));
        
        assert!(result.is_some(), "x=1の解が見つからない");
        let x = result.unwrap();
        assert_eq!(x, BigUint::one(), "x=1が期待されるが異なる値");
    }
}
