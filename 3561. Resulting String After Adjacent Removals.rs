impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack = Vec::with_capacity(s.len());

        for b in s.bytes() {
            stack.push(b);

            let len = stack.len();
            if len < 2 {
                continue;
            }

            let d = stack[len - 1].abs_diff(stack[len - 2]);
            if matches!(d, 1 | 25) {
                stack.pop();
                stack.pop();
            }
        }

        String::from_utf8(stack).unwrap()
    }
}
