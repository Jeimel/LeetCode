impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let mut parent: Vec<usize> = (0..n as usize).collect();

        requests
            .iter()
            .map(|req| {
                let ru = Self::find(&mut parent, req[0] as usize);
                let rv = Self::find(&mut parent, req[1] as usize);

                let blocked = restrictions.iter().any(|r| {
                    let rx = Self::find(&mut parent, r[0] as usize);
                    let ry = Self::find(&mut parent, r[1] as usize);

                    (rx == ru && ry == rv) || (rx == rv && ry == ru)
                });

                if !blocked {
                    parent[ru] = rv;
                }
                !blocked
            })
            .collect()
    }

    fn find(parent: &mut Vec<usize>, i: usize) -> usize {
        if parent[i] != i {
            parent[i] = Self::find(parent, parent[i]);
        }

        parent[i]
    }
}
