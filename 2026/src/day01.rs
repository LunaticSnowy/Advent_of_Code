use std::collections::HashMap;

enum FrequencyOrder
{
    MostFrequent,
    LeastFrequent,
}

fn parser() -> Vec<&'static str>
{
    let input: &'static str = include_str!("../input/day01.txt");

    let lines: std::str::Lines<'static> = input.lines();

    let data_set: Vec<&'static str> = lines.collect();

    return data_set;
}

fn count_occurrences(data_set: Vec<&'static str>) -> HashMap<u32, u32>
{
    let mut id_counts: HashMap<u32, u32> = HashMap::new();

    for line in data_set
    {
        let line: &str = line;

        let id: u32 = line.parse::<u32>().unwrap();

        let count: &mut u32 = id_counts.entry(id).or_insert(0);

        *count += 1;
    }

    return id_counts;
}

fn get_top_three(
    id_counts: &HashMap<u32, u32>,
    frequency_order: FrequencyOrder
) -> Vec<(u32, u32)>
{
    let mut sorted_ids: Vec<(u32, u32)> = id_counts
        .iter()
        .map(|(&id, &frequency)| (id, frequency))
        .collect();

    match frequency_order
    {
        FrequencyOrder::MostFrequent =>
        {
            sorted_ids.sort_unstable_by(
                |a: &(u32, u32), b: &(u32, u32)| b.1.cmp(&a.1)
            );
        }

        FrequencyOrder::LeastFrequent =>
        {
            sorted_ids.sort_unstable_by(
                |a: &(u32, u32), b: &(u32, u32)| a.1.cmp(&b.1)
            );
        }
    }

    let top_three: Vec<(u32, u32)> = sorted_ids
        .into_iter()
        .take(3)
        .collect();

    return top_three;
}

fn calculate_product(top_three: &Vec<(u32, u32)>) -> u64
{
    let mut result: u64 = 1;

    for entry in top_three
    {
        let entry: &(u32, u32) = entry;

        let id: u32 = entry.0;

        result *= id as u64;
    }

    return result;
}

fn print_results(
    title: &str,
    results: &Vec<(u32, u32)>,
    product: u64
)
{
    println!("\n{}", title);

    for entry in results
    {
        let entry: &(u32, u32) = entry;

        let id: u32 = entry.0;
        let frequency: u32 = entry.1;

        println!("ID: {}, Frequency: {}", id, frequency);
    }

    println!("Product: {}", product);
}

pub fn solve()
{
    let data_set: Vec<&'static str> = parser();

    let id_counts: HashMap<u32, u32> =
        count_occurrences(data_set);

    let most_frequent: Vec<(u32, u32)> =
        get_top_three(&id_counts, FrequencyOrder::MostFrequent);

    let most_frequent_product: u64 =
        calculate_product(&most_frequent);

    let least_frequent: Vec<(u32, u32)> =
        get_top_three(&id_counts, FrequencyOrder::LeastFrequent);

    let least_frequent_product: u64 =
        calculate_product(&least_frequent);

    print_results(
        "Three Most Frequent IDs",
        &most_frequent,
        most_frequent_product
    );

    print_results(
        "Three Least Frequent IDs",
        &least_frequent,
        least_frequent_product
    );
}
