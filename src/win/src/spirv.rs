//! Builds the two small compute shaders of the speed test (`gpu_speed.rs`) as SPIR-V words, so that
//! no shader compiler is needed. The numbers are the opcodes and enums of the SPIR-V specification
//! (unified1) and of SPV_KHR_cooperative_matrix.

pub const LOCAL_SIZE: u32 = 256;
pub const MULS_PER_LOOP: u64 = 16;
pub const FMAS_PER_LOOP: u64 = 64;
/// Words at the start of the buffer that hold the input matrices; the results follow.
pub const INPUT_WORDS: u32 = 4096;

struct Asm { words: Vec<u32>, next: u32 }

impl Asm {
    fn id(&mut self) -> u32 { self.next += 1; self.next - 1 }
    fn op(&mut self, code: u32, args: &[u32]) {
        self.words.push(((args.len() as u32 + 1) << 16) | code);
        self.words.extend_from_slice(args);
    }
    /// Instruction with result type and result id.
    fn val(&mut self, code: u32, ty: u32, args: &[u32]) -> u32 {
        let id = self.id();
        let mut a = vec![ty, id];
        a.extend_from_slice(args);
        self.op(code, &a);
        id
    }
    /// Instruction with a result id only (types).
    fn ty(&mut self, code: u32, args: &[u32]) -> u32 {
        let id = self.id();
        let mut a = vec![id];
        a.extend_from_slice(args);
        self.op(code, &a);
        id
    }
}

fn text(s: &str) -> Vec<u32> {
    let mut b = s.as_bytes().to_vec();
    b.push(0);
    while b.len() % 4 != 0 { b.push(0); }
    b.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

/// FP16 matrix multiply `m x n x k` on the Tensor Cores; the sum is kept as FP32 or FP16.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub m: u32,
    pub n: u32,
    pub k: u32,
    pub fp32_sum: bool,
}

/// `Some` builds the Tensor Core test, `None` the plain FP32 shader test.
pub fn build(matrix: Option<Matrix>) -> Vec<u32> {
    let mut a = Asm { words: vec![0x0723_0203, 0x0001_0600, 0, 0, 0], next: 1 };
    let (main, gid, buf, pc, glsl) = (a.id(), a.id(), a.id(), a.id(), a.id());
    a.op(17, &[1]); // Shader
    a.op(17, &[5345]); // VulkanMemoryModel
    if matrix.is_some() {
        a.op(17, &[9]); // Float16
        a.op(17, &[6022]); // CooperativeMatrixKHR
        a.op(10, &text("SPV_KHR_cooperative_matrix"));
    }
    let mut ext = vec![glsl];
    ext.extend(text("GLSL.std.450"));
    a.op(11, &ext);
    a.op(14, &[0, 3]); // Logical, Vulkan
    let mut entry = vec![5, main];
    entry.extend(text("main"));
    entry.extend([gid, buf, pc]);
    a.op(15, &entry);
    a.op(16, &[main, 17, LOCAL_SIZE, 1, 1]);

    let (arr, block, pcb) = (a.id(), a.id(), a.id());
    a.op(71, &[gid, 11, 28]); // GlobalInvocationId
    a.op(71, &[arr, 6, 4]); // ArrayStride 4
    a.op(71, &[block, 2]);
    a.op(72, &[block, 0, 35, 0]);
    a.op(71, &[buf, 34, 0]);
    a.op(71, &[buf, 33, 0]);
    a.op(71, &[pcb, 2]);
    a.op(72, &[pcb, 0, 35, 0]);

    let void = a.ty(19, &[]);
    let fnt = a.ty(33, &[void]);
    let boolt = a.ty(20, &[]);
    let u = a.ty(21, &[32, 0]);
    let f = a.ty(22, &[32]);
    let v3 = a.ty(23, &[u, 3]);
    let p_in = a.ty(32, &[1, v3]);
    a.op(29, &[arr, u]);
    a.op(30, &[block, arr]);
    a.op(30, &[pcb, u]);
    let p_block = a.ty(32, &[12, block]);
    let p_u = a.ty(32, &[12, u]);
    let p_pcb = a.ty(32, &[9, pcb]);
    let p_pcu = a.ty(32, &[9, u]);
    a.op(59, &[p_in, gid, 1]);
    a.op(59, &[p_block, buf, 12]);
    a.op(59, &[p_pcb, pc, 9]);
    let c0 = a.val(43, u, &[0]);
    let c1 = a.val(43, u, &[1]);
    let c_in = a.val(43, u, &[INPUT_WORDS]);

    // Types and constants of the matrix test have to come before the function.
    struct Mat { a: u32, b: u32, c: u32, cf: u32, f32r: bool, zero: u32, stride_a: u32, stride_b: u32, offs: Vec<u32> }
    let mat = matrix.map(|Matrix { m, n, k, fp32_sum: f32r }| {
        let h = a.ty(22, &[16]);
        let cf = if f32r { f } else { h };
        let scope = a.val(43, u, &[3]);
        let (cm, cn, ck) = (a.val(43, u, &[m]), a.val(43, u, &[n]), a.val(43, u, &[k]));
        let c2 = a.val(43, u, &[2]);
        let ta = a.ty(4456, &[h, scope, cm, ck, c0]);
        let tb = a.ty(4456, &[h, scope, ck, cn, c1]);
        let tc = a.ty(4456, &[cf, scope, cm, cn, c2]);
        let z = a.val(43, cf, &[0]);
        let zero = a.val(44, tc, &[z]);
        let stride_a = a.val(43, u, &[(k / 2).max(1)]);
        let stride_b = a.val(43, u, &[(n / 2).max(1)]);
        let offs = (0..8).map(|i| a.val(43, u, &[i * 256])).collect();
        Mat { a: ta, b: tb, c: tc, cf, f32r, zero, stride_a, stride_b, offs }
    });
    let fconst: Vec<u32> = (0..10u32).map(|i| a.val(43, f, &[(0.5f32 + i as f32 * 0.04).to_bits()])).collect();

    a.op(54, &[void, main, 0, fnt]);
    let entry_l = a.ty(248, &[]);
    let g = a.val(61, v3, &[gid]);
    let gx = a.val(81, u, &[g, 0]);
    let pn = a.val(65, p_pcu, &[pc, c0]);
    let n = a.val(61, u, &[pn]);
    let (mut ma, mut mb) = (vec![], vec![]);
    let accs = if mat.is_some() { 4 } else { 8 };
    let mut init = vec![];
    if let Some(m) = &mat {
        for i in 0..4 {
            let p = a.val(65, p_u, &[buf, c0, m.offs[i]]);
            ma.push(a.val(4457, m.a, &[p, c0, m.stride_a]));
            let p = a.val(65, p_u, &[buf, c0, m.offs[4 + i]]);
            mb.push(a.val(4457, m.b, &[p, c0, m.stride_b]));
            init.push(m.zero);
        }
    } else {
        let gf = a.val(112, f, &[gx]); // ConvertUToF: different start value for every thread
        for i in 0..accs { init.push(a.val(129, f, &[gf, fconst[i]])); }
    }
    let (head, body, cont, merge) = (a.id(), a.id(), a.id(), a.id());
    a.op(249, &[head]);
    a.op(248, &[head]);
    let acc_t = mat.as_ref().map_or(f, |m| m.c);
    let i_next = a.id();
    let out: Vec<u32> = (0..accs).map(|_| a.id()).collect();
    let i_phi = a.val(245, u, &[c0, entry_l, i_next, cont]);
    let phis: Vec<u32> = (0..accs).map(|k| a.val(245, acc_t, &[init[k], entry_l, out[k], cont])).collect();
    let cond = a.val(176, boolt, &[i_phi, n]);
    a.op(246, &[merge, cont, 0]);
    a.op(250, &[cond, body, merge]);
    a.op(248, &[body]);
    let mut cur = phis.clone();
    if mat.is_some() {
        for r in 0..4 {
            for k in 0..4 {
                let last = r == 3;
                let id = if last { out[k] } else { a.id() };
                a.op(4459, &[acc_t, id, ma[k], mb[(k + r) % 4], cur[k]]);
                cur[k] = id;
            }
        }
    } else {
        for r in 0..8 {
            for k in 0..8 {
                let id = if r == 7 { out[k] } else { a.id() };
                a.op(12, &[f, id, glsl, 50, cur[k], fconst[(k + r) % 9], fconst[9 - k]]); // Fma
                cur[k] = id;
            }
        }
    }
    a.op(249, &[cont]);
    a.op(248, &[cont]);
    a.op(128, &[u, i_next, i_phi, c1]);
    a.op(249, &[head]);
    a.op(248, &[merge]);
    let mut sum = phis[0];
    for p in &phis[1..] { sum = a.val(129, acc_t, &[sum, *p]); }
    let mut res = sum;
    if let Some(m) = &mat {
        res = a.val(81, m.cf, &[sum, 0]);
        if !m.f32r { res = a.val(115, f, &[res]); }
    }
    let bits = a.val(124, u, &[res]);
    let at = a.val(128, u, &[c_in, gx]);
    let p = a.val(65, p_u, &[buf, c0, at]);
    a.op(62, &[p, bits]);
    a.op(253, &[]);
    a.op(56, &[]);
    a.words[3] = a.next;
    a.words
}
