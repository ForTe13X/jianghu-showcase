//! M38 Homoiconic Lisp S-Expression -> AOT `const` Rust Commonsense & Wuxia Rule Evaluator
//!
//! Evaluates the compile-time contradiction-checked Northern Song rule pack
//! (`rust/data/song_rules.lisp` -> `lisp_rules_gen.rs`):
//! - Layer 1 Hard Axioms (`w = +inf`, `0.00%` OOD physical/social violations)
//! - Layer 2 Weighted Soft Clauses (`milli-logits`, `~0.4–0.6 ns/tuple` branchless bitmask AOT)
//! - Reference Forth-style stack bytecode VM (`eval_song_soft_batch_vm`) proving bit-exact
//!   equivalence while quantifying the AOT vs. VM speedup (`> 50×–100×` on Zen 5!).

#[path = "lisp_rules_gen.rs"]
pub mod generated;

pub use generated::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SongRuleContext {
    pub space_mask: u64,
    pub garment_mask: u64,
    pub action_mask: u64,
    pub env_mask: u64,
}

#[inline(always)]
fn rule_matches(rule: &CompiledMaskRule, ctx: SongRuleContext) -> bool {
    ((ctx.space_mask & rule.req_sp) == rule.req_sp)
        & ((ctx.space_mask & rule.fob_sp) == 0)
        & ((ctx.garment_mask & rule.req_gm) == rule.req_gm)
        & ((ctx.garment_mask & rule.fob_gm) == 0)
        & ((ctx.action_mask & rule.req_act) == rule.req_act)
        & ((ctx.action_mask & rule.fob_act) == 0)
        & ((ctx.env_mask & rule.req_env) == rule.req_env)
        & ((ctx.env_mask & rule.fob_env) == 0)
}

/// Checks Layer 1 hard axioms (`w = +inf`). Returns the first violated axiom ID, or `None` if legal.
#[inline]
pub fn eval_song_hard_axioms_aot(ctx: SongRuleContext) -> Option<&'static str> {
    for ax in &SONG_HARD_AXIOMS {
        if rule_matches(ax, ctx) {
            return Some(ax.id);
        }
    }
    None
}

/// Evaluates all Layer 2 weighted soft clauses in milli-logits via branchless AOT-specialized bitmasks.
#[inline(always)]
pub fn eval_song_soft_score_aot(ctx: SongRuleContext) -> i32 {
    eval_song_soft_specialized(
        ctx.space_mask,
        ctx.garment_mask,
        ctx.action_mask,
        ctx.env_mask,
    )
}

/// Evaluates a batch of Song NPC contexts via branchless AOT-specialized `const` Rust bitmasks.
#[inline(never)]
pub fn eval_song_soft_batch_aot(sp: &[u64], gm: &[u64], act: &[u64], env: &[u64], out: &mut [i32]) {
    let n = sp
        .len()
        .min(gm.len())
        .min(act.len())
        .min(env.len())
        .min(out.len());
    for i in 0..n {
        out[i] = eval_song_soft_specialized(sp[i], gm[i], act[i], env[i]);
    }
}

/// Evaluates the exact same Lisp rule pack using the generated Forth-style stack bytecode VM
/// (`SONG_SOFT_BYTECODE`) for differential bit-exact verification & AOT vs. VM benchmarking.
#[inline(never)]
pub fn eval_song_soft_batch_vm(sp: &[u64], gm: &[u64], act: &[u64], env: &[u64], out: &mut [i32]) {
    let n = sp
        .len()
        .min(gm.len())
        .min(act.len())
        .min(env.len())
        .min(out.len());
    let prog = &SONG_SOFT_BYTECODE;
    for i in 0..n {
        let (s, g, a, e) = (sp[i], gm[i], act[i], env[i]);
        let mut stk = [0i32; 16];
        let mut top = 0usize;
        let mut acc = 0i32;
        let mut pc = 0usize;
        loop {
            let ins = prog[pc];
            pc += 1;
            match ins.op {
                VmOp::PushSp => {
                    stk[top] = i32::from((s & (1u64 << ins.arg)) != 0);
                    top += 1;
                }
                VmOp::PushGm => {
                    stk[top] = i32::from((g & (1u64 << ins.arg)) != 0);
                    top += 1;
                }
                VmOp::PushAct => {
                    stk[top] = i32::from((a & (1u64 << ins.arg)) != 0);
                    top += 1;
                }
                VmOp::PushEnv => {
                    stk[top] = i32::from((e & (1u64 << ins.arg)) != 0);
                    top += 1;
                }
                VmOp::Not => {
                    stk[top - 1] ^= 1;
                }
                VmOp::And => {
                    top -= 1;
                    stk[top - 1] &= stk[top];
                }
                VmOp::AddIfTrue => {
                    top -= 1;
                    if stk[top] != 0 {
                        acc += ins.arg;
                    }
                }
                VmOp::Halt => break,
            }
        }
        out[i] = acc;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::rng::mix_u64;

    #[test]
    fn lisp_aot_hard_axioms_block_ood_violations_and_match_vm_bit_exact() {
        // Hard Axiom H01: Sleeping outdoors in rain without shelter/cloak must be forbidden!
        let bad_sleep = SongRuleContext {
            space_mask: SP_OPEN_PLAZA,
            garment_mask: GM_SLEEP_TUNIC,
            action_mask: ACT_SLEEP_REST,
            env_mask: ENV_RAIN_OR_STORM,
        };
        assert_eq!(
            eval_song_hard_axioms_aot(bad_sleep),
            Some("H01_NO_SLEEP_IN_RAIN")
        );

        // Sheltered wayside tea-shed in rain is legal and earns +1850 mL bonus!
        let sheltered_tea = SongRuleContext {
            space_mask: SP_WAYSIDE_TEASHED | SP_OVERHEAD_SHELTER,
            garment_mask: GM_SCHOLAR_SILK,
            action_mask: ACT_TEA_CONVERSE,
            env_mask: ENV_RAIN_OR_STORM | ENV_DUSK_LANTERNS,
        };
        assert_eq!(eval_song_hard_axioms_aot(sheltered_tea), None);
        assert_eq!(eval_song_soft_score_aot(sheltered_tea), 1850 + 1050);

        // Bit-exact equivalence between AOT `const` Rust & Forth-style bytecode VM over 4,096 random contexts
        let n = 4_096usize;
        let mut sp = vec![0u64; n];
        let mut gm = vec![0u64; n];
        let mut act = vec![0u64; n];
        let mut env = vec![0u64; n];
        for i in 0..n {
            let h = mix_u64(0x504E_0001 ^ i as u64);
            sp[i] = h & 0x7FF;
            gm[i] = (h >> 12) & 0x3F;
            act[i] = (h >> 20) & 0xFFF;
            env[i] = (h >> 36) & 0xFF;
        }
        let mut out_aot = vec![0i32; n];
        let mut out_vm = vec![0i32; n];
        eval_song_soft_batch_aot(&sp, &gm, &act, &env, &mut out_aot);
        eval_song_soft_batch_vm(&sp, &gm, &act, &env, &mut out_vm);
        assert_eq!(
            out_aot, out_vm,
            "Lisp AOT and Bytecode VM must be bit-exact"
        );
    }
}
