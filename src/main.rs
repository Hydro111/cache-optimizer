use std::{collections::HashMap, env, error::Error, io::stdin, iter::{self}, time::Instant};

use csv::WriterBuilder;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let target_path = &args[1];
    let bit_limit = &args[2].parse::<u32>()?;
    let min_written_hit_rate = &args.get(3).unwrap_or(&"0.0".to_string()).parse::<f32>()?;

    let max_bytes = bit_limit / 8;

    let input = stdin().lines();
    let addrs: Vec<u32> = input.filter_map(
        |x| x.unwrap().parse::<u32>().ok()
    ).collect();

    // Extra test
    // let mut cache: Cache = Cache::new(16, 2, 2);
    // let (hits, misses) = cache.simulate(&addrs);
    // println!("hits: {hits}, misses: {misses}");
    // println!("total bits: {}", total_cache_bits(16, 2, 2));
    // panic!();
    // End Extra test

    let mut results : Vec<(u32, u32, u32, f32)> = Vec::new();

    println!("Starting simulation for {} bit cap.", {bit_limit});
    println!("\n   ...\n");

    let start = Instant::now();
    for blocks_per_set in 1..9 {
        for block_size_bits in 0..states_to_bits(max_bytes) {
            let block_size = 1 << block_size_bits;
            for set_count in 2..max_bytes {
                if total_cache_bits(block_size, blocks_per_set, set_count) > *bit_limit {
                    if set_count > 2 {
                        let mut cache: Cache = Cache::new(block_size, blocks_per_set, set_count - 1);
                        let (hits, misses) = cache.simulate(&addrs);
                        results.push((block_size, blocks_per_set, set_count - 1, (hits as f32) / ((misses + hits) as f32)));
                    }
                    break;
                }
            }
        }
    }
    let end = Instant::now();
    let duration = end - start; 

    println!("Ran {} simulations in {:?}.", results.len(), duration);

    let mut best_result = (0,0,0,0.0);
    for result in &results {
        if result.3 > best_result.3 {
            best_result = *result;
        }
    }
    println!(
        "Best result obtains a hit rate of {}, using:\n  block size     = {}\n  blocks per set = {}\n  set count      = {}\n    total bits = {}\n",
        best_result.3,
        best_result.0,
        best_result.1,
        best_result.2,
        total_cache_bits(best_result.0, best_result.1, best_result.2)
    );

    println!("Writing results...");

    let mut ordered_results: HashMap<u32, HashMap<u32, f32>> = HashMap::new();

    for result in &results {
        if ordered_results.contains_key(&result.0) {
            ordered_results.get_mut(&result.0).unwrap().insert(result.1, result.3);
        } else {
            ordered_results.insert(result.0, HashMap::new());
            ordered_results.get_mut(&result.0).unwrap().insert(result.1, result.3);
        }
    }

    let mut writer = WriterBuilder::new()
        .delimiter(b' ')
        .flexible(true)
        .from_path(target_path)
        .unwrap()
    ;

    for i in 1..max_bytes {
        if let Some(line) = ordered_results.get(&i) {
            writer.write_field(format!("{}", i))?;
            for j in 1..9 {
                if let Some(hit_rate) = line.get(&j) && *hit_rate >= *min_written_hit_rate {
                    writer.write_field(format!("{}", hit_rate))?;
                }
            }
            writer.write_record(iter::empty::<&str>())?;
            writer.flush()?;
        }
    }

    Ok(())
}

#[derive(Clone, Copy, Debug)]
struct CacheBlock {
    pub valid: bool,
    pub tag: u32,
    pub age: u32,
}

#[derive(Clone, Debug)]
struct CacheSet {
    blocks: Vec<CacheBlock>,
    blocks_per_set: u32,
}

#[derive(Clone, Debug)]
struct Cache {
    sets: Vec<CacheSet>,
    block_size: u32,
    set_count: u32,
}

impl CacheSet {
    fn new(blocks_per_set: u32) -> Self {
        Self {
            blocks: (0..blocks_per_set).map(|i| CacheBlock{ valid: false, tag: 0, age: i }).collect(),
            blocks_per_set
        }
    }

    fn reset(&mut self) {
        for i in 0..self.blocks_per_set {
            self.blocks[i as usize].valid = false;
            self.blocks[i as usize].age = i;
        }
    }

    fn try_access(&mut self, addr: u32, tag_bit_location: u32) -> bool {
        let new_tag = bit_extract(addr, tag_bit_location, None);

        let mut oldest_index: usize = 0;
        let mut oldest_age: u32 = self.blocks[0].age;

        for i in 0..self.blocks_per_set {
            let block = &mut self.blocks[i as usize];
            if block.tag == new_tag && block.valid {
                // Cache hit, exit out
                let previous_block_age = block.age;

                for other_block in self.blocks.iter_mut() {
                    if other_block.age < previous_block_age {
                        other_block.age += 1;
                    } else if other_block.age == previous_block_age {
                        // mark this block as most recent
                        other_block.age = 0;
                    }
                }
                return true;
            }

            // Keep track of oldest block, which will be kicked out if this is a miss
            if block.age > oldest_age {
                oldest_index = i as usize;
                oldest_age = block.age;
            } 
        }
        // Cache miss. Kick the oldest block and return the result

        for other_block in self.blocks.iter_mut() {
            other_block.age += 1;
        }

        self.blocks[oldest_index].age = 0;
        self.blocks[oldest_index].tag = new_tag;
        self.blocks[oldest_index].valid = true;

        return false;
    }
}

impl Cache {
    fn new(block_size: u32, blocks_per_set: u32, set_count: u32) -> Self {
        Self {
            sets: (0..set_count).map(|_| CacheSet::new(blocks_per_set)).collect(),
            block_size,
            set_count,
        }
    }

    fn simulate(&mut self, trace: &Vec<u32>) -> (u32, u32) {
        let set_bit_location = states_to_bits(self.block_size);
        let tag_bit_location = set_bit_location + states_to_bits(self.set_count);

        for set in self.sets.iter_mut() {
            set.reset();
        }

        let mut hits: u32 = 0;
        let mut misses: u32 = 0;
        for addr in trace {
            let set_index = bit_extract(*addr, set_bit_location, Some(states_to_bits(self.set_count))) as usize;
            if self.sets[set_index].try_access(*addr, tag_bit_location) {
                hits += 1;
            } else {
                misses += 1;
            }
        }

        return (hits, misses);
    }
}



fn total_cache_bits(block_size: u32, blocks_per_set: u32, set_count: u32) -> u32 {
    let tag_bits = 32 - states_to_bits(set_count) - states_to_bits(block_size);
    let data_bits = block_size * 8;
    let age_bits = states_to_bits(blocks_per_set);
    let validity_bit = 1;

    let bits_per_block = tag_bits + data_bits + age_bits + validity_bit;

    set_count * blocks_per_set * bits_per_block
}

fn states_to_bits(state_count: u32) -> u32 {
    31 - state_count.leading_zeros()
}

fn bit_extract(x: u32, start: u32, length: Option<u32>) -> u32 {
    if let Some(length) = length {
        (x >> start) & ((1 << length) - 1)
    } else {
        x >> start
    }
}