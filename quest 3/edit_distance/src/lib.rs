#[allow(dead_code)]

pub fn edit_distance(source: &str, target: &str) -> usize {
    let x = source.len();
    let y = target.len();
    //
    let s1: Vec<char> = source.chars().collect();
    let s2: Vec<char> = target.chars().collect();
    //
    let mut dp = vec![vec![0; y + 1]; x + 1];
    for i in 0..=x {
        //delete all first
        dp[i][0] = i;
    }
    for j in 0..=y {
        //insert all first
        dp[0][j] = j;
    }
    // then we compare
    for i in 1..=x {
        for j in 1..=y {
            if s1[i - 1] == s2[j - 1] {
                // no op here
                // println!("s1 => {} , index i = {}, s1 => {},index j = {} ",s1[i -1] , i -1 , s2[j -1], j -1);
                dp[i][j] = dp[i - 1][j - 1];
                // println!(
                //     " matched ==> dp = {} , s1=> {} ,s2=> {} ",
                //     dp[i][j], s1[i -1] as char, s2[j-1] as char
                // )
            } else {
                // eithe insert / delete / replace
                let insert = dp[i][j - 1];
                let delete = dp[i - 1][j];
                let replace = dp[i - 1][j - 1];
                let mut min_c = insert;
                // if delete < min_c {
                //     min_c = delete;
                // }
                // if replace < min_c {
                //     min_c = replace;
                // }
                min_c = std::cmp::min(insert, std::cmp::min(delete, replace));
                // min_c.min(insert, delete.min(replace));
                dp[i][j] = min_c + 1;
            }
        }
    }
    dp[x][y]
}
