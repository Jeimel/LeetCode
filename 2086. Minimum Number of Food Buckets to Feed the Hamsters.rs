impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let (mut hamsters, mut buckets) = (hamsters.into_bytes(), 0);

        for i in 0..hamsters.len() {
            if hamsters[i] == b'.' || hamsters[i] == b'F' {
                continue;
            }

            let (left, right) = (i == 0, i == hamsters.len() - 1);

            if (!left && hamsters[i - 1] == b'F') || (!right && hamsters[i + 1] == b'F') {
                continue;
            }

            if (left || hamsters[i - 1] == b'H') && (right || hamsters[i + 1] == b'H') {
                return -1;
            }

            buckets += 1;

            if !right && hamsters[i + 1] == b'.' {
                hamsters[i + 1] = b'F';
            }
        }

        buckets
    }
}
