use crate::timezone::City;
use chrono::prelude::*;
use chrono::Duration;
use chrono_tz::Tz;

pub fn get_hours(cities: &Vec<City>, rows_count_query: Option<usize>) -> Vec<Vec<u32>> {
    let mut table_rows = new_table_rows(rows_count_query);

    for city in cities {
        add_hours(city.now(), &mut table_rows);
    }

    table_rows
}

fn new_table_rows(rows_count_query: Option<usize>) -> Vec<Vec<u32>> {
    let mut table_rows = Vec::new();

    let rows_count = rows_count_query.unwrap_or(5);

    for _ in 0..rows_count {
        table_rows.push(Vec::new());
    }

    table_rows
}

fn add_hours(mut local_time: DateTime<Tz>, table_rows: &mut Vec<Vec<u32>>) {
    // so the loop shows the current hour at the top of the table
    local_time -= Duration::hours(1);

    for row in table_rows {
        local_time += Duration::hours(1);
        row.push(local_time.hour());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialise_table_of_5_rows() {
        let answer: Vec<Vec<u32>> = vec![vec![], vec![], vec![], vec![], vec![]];
        assert_eq!(new_table_rows(Some(5)), answer);
    }

    #[test]
    fn test_initialise_table_of_24_rows() {
        let answer: Vec<Vec<u32>> = vec![
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ];
        assert_eq!(new_table_rows(Some(24)), answer);
    }

    #[test]
    fn test_can_generate_table_content_for_london_with_5_rows() {
        let local_time = Utc
            .with_ymd_and_hms(2026, 11, 20, 19, 30, 10)
            .unwrap()
            .with_timezone(&Tz::Europe__London);
        let mut table_rows = vec![vec![], vec![], vec![], vec![], vec![]];

        add_hours(local_time, &mut table_rows);

        assert_eq!(
            table_rows,
            vec![vec![19], vec![20], vec![21], vec![22], vec![23]]
        );
    }

    #[test]
    fn test_can_generate_table_content_for_paris_with_5_rows() {
        let local_time = Utc
            .with_ymd_and_hms(2026, 11, 20, 19, 30, 10)
            .unwrap()
            .with_timezone(&Tz::Europe__Paris);
        let mut table_rows = vec![vec![], vec![], vec![], vec![], vec![]];

        add_hours(local_time, &mut table_rows);

        assert_eq!(
            table_rows,
            vec![vec![20], vec![21], vec![22], vec![23], vec![0]]
        );
    }

    #[test]
    fn test_can_generate_table_content_for_london_with_24_rows() {
        let local_time = Utc
            .with_ymd_and_hms(2026, 11, 20, 19, 30, 10)
            .unwrap()
            .with_timezone(&Tz::Europe__London);
        let mut table_rows = vec![
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ];

        add_hours(local_time, &mut table_rows);

        assert_eq!(
            table_rows,
            vec![
                vec![19],
                vec![20],
                vec![21],
                vec![22],
                vec![23],
                vec![0],
                vec![1],
                vec![2],
                vec![3],
                vec![4],
                vec![5],
                vec![6],
                vec![7],
                vec![8],
                vec![9],
                vec![10],
                vec![11],
                vec![12],
                vec![13],
                vec![14],
                vec![15],
                vec![16],
                vec![17],
                vec![18]
            ]
        );
    }

    #[test]
    fn test_can_add_paris_column_to_hours_table() {
        let local_time = Utc
            .with_ymd_and_hms(2026, 11, 20, 19, 30, 10)
            .unwrap()
            .with_timezone(&Tz::Europe__Paris);
        let mut table_rows = vec![vec![19], vec![20], vec![21], vec![22], vec![23]];

        add_hours(local_time, &mut table_rows);

        assert_eq!(
            table_rows,
            vec![
                vec![19, 20],
                vec![20, 21],
                vec![21, 22],
                vec![22, 23],
                vec![23, 0]
            ]
        );
    }
}
