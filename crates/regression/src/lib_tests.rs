use super::in_order;

#[test]
fn in_order_keeps_the_jobs_order_at_any_worker_count() {
    let jobs: Vec<u32> = (0..50).collect();
    let doubled: Vec<u32> = jobs.iter().map(|j| j * 2).collect();
    for workers in [1, 3, 8] {
        assert_eq!(in_order(&jobs, workers, |j| j * 2), doubled);
    }
}

#[test]
#[should_panic(expected = "stopped at 7")]
fn in_order_raises_a_job_s_panic() {
    let jobs: Vec<u32> = (0..20).collect();
    in_order(&jobs, 3, |&j| assert_ne!(j, 7));
}

#[test]
fn in_order_runs_nested_rayon_work_on_its_own_workers() {
    let jobs: Vec<u32> = (0..6).collect();
    for workers in [1, 3, 8] {
        let threads = in_order(&jobs, workers, |_| rayon::current_num_threads());
        assert!(threads.iter().all(|&n| n == workers), "{threads:?}");
    }
}
