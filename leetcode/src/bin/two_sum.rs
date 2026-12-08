use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut map: HashMap<i32, i32> = HashMap::new();

        for (i, num) in nums.iter().enumerate() {
            map.insert(*num, i as i32);
        }

        for (i, num) in nums.iter().enumerate() {
            let to_find = target - num;

            if let Some(found_value) = map.get(&to_find) && *found_value != i as i32 {
                return vec![i as i32, *found_value];
            }
        }

        return vec![]
    }
}

fn main() {
    let result = Solution::two_sum(vec![2, 7, 11, 15], 9);

    println!("{:?}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_one() {
        assert_eq!(
            Solution::two_sum(vec![2, 7, 11, 15], 9),
            vec![0, 1]
        );
    }

    #[test]
    fn example_two() {
        assert_eq!(
            Solution::two_sum(vec![3, 2, 4], 6),
            vec![1, 2]
        );
    }
}