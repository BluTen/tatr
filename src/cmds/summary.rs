use std::collections::BTreeMap;

use crate::{Result, task, utils};
use clap::Args;

#[derive(Args)]
pub(crate) struct SummaryArgs {
    /// Get summary for tags with all statuses
    #[arg(short, long, default_value = "false")]
    all: bool,

    /// Statuses to print summary of
    #[arg(default_value = "OPEN")]
    statuses: Vec<task::Status>,
}

pub(crate) fn summary(args: SummaryArgs) -> Result<()> {
    let path = utils::find_tasks_dir()?;
    let tasks = task::read_all_tasks(&path)?;

    #[derive(Debug, Default)]
    struct Stat {
        total: u32,
        untagged: u32,
        tagged: BTreeMap<task::Tag, u32>,
    }

    let mut counts: BTreeMap<task::Status, Stat> = BTreeMap::new();

    for (_huid, task) in tasks {
        if args.all || args.statuses.contains(&task.status) {
            let stat = counts.entry(task.status).or_default();

            stat.total += 1;

            if task.tags.is_empty() {
                stat.untagged += 1;
            } else {
                for tag in task.tags {
                    let tag_count = stat.tagged.entry(tag).or_default();
                    *tag_count += 1;
                }
            }
        }
    }

    if counts.is_empty() {
        println!("No tasks with said statuses found.");
        return Ok(());
    }

    for (i, (status, stat)) in counts.iter().enumerate() {
        if i > 0 {
            println!();
        }

        println!("STATUS:   {}", status);
        println!("TOTAL:    {}", stat.total);
        println!("UNTAGGED: {}", stat.untagged);

        if stat.tagged.is_empty() {
            continue;
        }
        println!("TAGGED:");

        let mut tag_counts = stat.tagged.iter().collect::<Vec<_>>();
        tag_counts.sort_by_key(|k| std::cmp::Reverse(k.1));

        let num_width = tag_counts[0].1.to_string().len();

        let tag_width = tag_counts
            .iter()
            .map(|(tag, _)| tag.as_str().chars().count())
            .max()
            .unwrap_or(0); // Cant reach since we check for emptiness above

        for (tag, count) in tag_counts {
            println!("    {:>tag_width$} =>  {:>num_width$}", tag, count);
        }
    }

    Ok(())
}
