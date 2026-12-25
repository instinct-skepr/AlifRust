// نواة العشوائي: مولّد ميرسين (MT19937) بنفس تهيئة CPython، منقولة من source/Modules/_RandomModule.cpp
// الأرقام والتسلسل مطابقة للأصل حرفياً؛ الاختبار في tests/parity.rs يقارن مع مخرجات بناء C++.

const N: usize = 624;
const M: usize = 397;
const MATRIX_A: u32 = 0x9908_b0df;
const UPPER_MASK: u32 = 0x8000_0000;
const LOWER_MASK: u32 = 0x7fff_ffff;

pub struct Random {
    state: [u32; N],
    index: usize,
}

impl Random {
    /// تهيئة ببذرة واحدة (init_genrand)
    pub fn from_u32(seed: u32) -> Self {
        let mut state = [0u32; N];
        state[0] = seed;
        for i in 1..N {
            state[i] = 1_812_433_253u32
                .wrapping_mul(state[i - 1] ^ (state[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        Self { state, index: N }
    }

    /// تهيئة بمصفوفة مفاتيح (init_by_array) — نفس ما تفعله بذرة C++ لعدد صحيح
    pub fn from_key(key: &[u32]) -> Self {
        let mut r = Self::from_u32(19650218);
        let mut i = 1usize;
        let mut j = 0usize;
        let mut k = if N > key.len() { N } else { key.len() };
        while k > 0 {
            r.state[i] = (r.state[i]
                ^ (r.state[i - 1] ^ (r.state[i - 1] >> 30)).wrapping_mul(1_664_525))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= N {
                r.state[0] = r.state[N - 1];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
            k -= 1;
        }
        for _ in 0..N - 1 {
            r.state[i] = (r.state[i]
                ^ (r.state[i - 1] ^ (r.state[i - 1] >> 30)).wrapping_mul(1_566_083_941))
            .wrapping_sub(i as u32);
            i += 1;
            if i >= N {
                r.state[0] = r.state[N - 1];
                i = 1;
            }
        }
        r.state[0] = 0x8000_0000;
        r.index = N;
        r
    }

    /// بذرة عدد صحيح غير سالب: تُقسم إلى كلمات 32 بت من الأقل أهمية
    pub fn from_int(seed: u64) -> Self {
        let bits = 64 - seed.leading_zeros();
        let words = if bits == 0 { 1 } else { ((bits - 1) / 32 + 1) as usize };
        let mut key = Vec::with_capacity(words);
        for w in 0..words {
            key.push((seed >> (32 * w)) as u32);
        }
        Self::from_key(&key)
    }

    pub fn gen_u32(&mut self) -> u32 {
        if self.index >= N {
            for kk in 0..N - M {
                let y = (self.state[kk] & UPPER_MASK) | (self.state[kk + 1] & LOWER_MASK);
                self.state[kk] = self.state[kk + M] ^ (y >> 1) ^ if y & 1 != 0 { MATRIX_A } else { 0 };
            }
            for kk in N - M..N - 1 {
                let y = (self.state[kk] & UPPER_MASK) | (self.state[kk + 1] & LOWER_MASK);
                self.state[kk] = self.state[kk + M - N] ^ (y >> 1) ^ if y & 1 != 0 { MATRIX_A } else { 0 };
            }
            let y = (self.state[N - 1] & UPPER_MASK) | (self.state[0] & LOWER_MASK);
            self.state[N - 1] = self.state[M - 1] ^ (y >> 1) ^ if y & 1 != 0 { MATRIX_A } else { 0 };
            self.index = 0;
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    /// عدد عشري في [0, 1) — نفس حساب genrand_res53
    pub fn random(&mut self) -> f64 {
        let a = (self.gen_u32() >> 5) as f64;
        let b = (self.gen_u32() >> 6) as f64;
        (a * 67_108_864.0 + b) * (1.0 / 9_007_199_254_740_992.0)
    }

    /// بتات عشوائية لـ ك <= 32 (المسار السريع في C++)؛ ما فوق ذلك يحتاج أعداداً كبيرة لم تُنقل بعد
    pub fn getrandbits(&mut self, k: u32) -> u32 {
        assert!(k <= 32, "getrandbits: ك أكبر من 32 لم يُنقل بعد");
        if k == 0 {
            return 0;
        }
        self.gen_u32() >> (32 - k)
    }
}
