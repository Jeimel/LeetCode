impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let mut adjacent = vec![vec![]; s.len()];

        for pair in pairs {
            let (a, b) = (pair[0] as usize, pair[1] as usize);

            adjacent[a].push(b);
            adjacent[b].push(a);
        }

        let (mut component, mut result, mut buckets) =
            (vec![None; s.len()], s.into_bytes(), vec![]);

        for i in 0..result.len() {
            if component[i].is_some() {
                continue;
            }

            let j = buckets.len();
            buckets.push([0; 26]);

            component[i] = Some(j);
            buckets[j][(result[i] - b'a') as usize] += 1;

            let mut stack = vec![i];

            while let Some(k) = stack.pop() {
                for &l in &adjacent[k] {
                    if component[l].is_some() {
                        continue;
                    }

                    component[l] = Some(j);
                    buckets[j][(result[l] - b'a') as usize] += 1;
                    stack.push(l);
                }
            }
        }

        for i in 0..result.len() {
            let j = component[i].unwrap();

            for k in 0..26 {
                if buckets[j][k] == 0 {
                    continue;
                }

                buckets[j][k] -= 1;
                result[i] = k as u8 + b'a';

                break;
            }
        }

        String::from_utf8(result).unwrap()
    }
}
