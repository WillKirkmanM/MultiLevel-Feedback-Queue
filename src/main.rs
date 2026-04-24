use std::collections::VecDeque;
use std::cmp::min;

/// Represents a single job/process in the system.
#[derive(Debug, Clone)]
pub struct Process {
    pub id: u32,
    pub cpu_burst: u32,             // Remaining execution time needed
    pub time_in_current_level: u32, // Track how long it has run in the current queue
}

impl Process {
    pub fn new(id: u32, cpu_burst: u32) -> Self {
        Self {
            id,
            cpu_burst,
            time_in_current_level: 0,
        }
    }
}

/// The Multilevel Feedback Queue Scheduler
pub struct Mlfq {
    queues: Vec<VecDeque<Process>>,
    time_quanta: Vec<u32>,   // Time slice allowed for each priority level
    boost_interval: u32,     // How often to boost all processes to Q0
    current_time: u32,       // Simulated system clock
}

impl Mlfq {
    /// Creates a new MLFQ scheduler.
    /// `time_quanta` defines the number of queues and their respective time slices.
    pub fn new(time_quanta: Vec<u32>, boost_interval: u32) -> Self {
        let num_queues = time_quanta.len();
        let mut queues = Vec::with_capacity(num_queues);
        for _ in 0..num_queues {
            queues.push(VecDeque::new());
        }

        Self {
            queues,
            time_quanta,
            boost_interval,
            current_time: 0,
        }
    }

    /// Adds a new process to the system (Rule 3: Enters at highest priority)
    pub fn add_process(&mut self, process: Process) {
        self.queues[0].push_back(process);
    }

    /// Rule 5: Move all processes back to the highest priority queue to prevent starvation
    fn boost_priorities(&mut self) {
        println!("[Time {}] 🚀 PRIORITY BOOST: Moving all processes to Q0.", self.current_time);
        for i in 1..self.queues.len() {
            while let Some(mut p) = self.queues[i].pop_front() {
                p.time_in_current_level = 0; // Reset their time allotment
                self.queues[0].push_back(p);
            }
        }
    }

    /// Finds the highest priority queue (lowest index) that has processes ready
    fn get_highest_priority_level(&self) -> Option<usize> {
        self.queues.iter().position(|q| !q.is_empty())
    }

    /// Checks if there are any pending processes across all queues
    fn has_processes(&self) -> bool {
        self.queues.iter().any(|q| !q.is_empty())
    }

    /// Main execution loop
    pub fn run(&mut self) {
        while self.has_processes() {
            // Check if it's time for a priority boost
            if self.current_time > 0 && self.current_time % self.boost_interval == 0 {
                self.boost_priorities();
            }

            let level = match self.get_highest_priority_level() {
                Some(l) => l,
                None => {
                    // System is idle; fast forward time
                    self.current_time += 1;
                    continue;
                }
            };

            // Grab the next process from the highest priority queue
            let mut process = self.queues[level].pop_front().unwrap();

            // Calculate exact run time for this burst.
            // It runs for the minimum of:
            // 1. Its remaining total CPU time.
            // 2. The remaining time in its current queue quantum.
            // 3. The time remaining until the next global priority boost.
            let time_until_boost = self.boost_interval - (self.current_time % self.boost_interval);
            let time_until_quantum_ends = self.time_quanta[level] - process.time_in_current_level;

            let run_time = min(
                process.cpu_burst,
                min(time_until_quantum_ends, time_until_boost),
            );

            println!(
                "  -> Running Process {} from Q{} for {} ticks. (Clock starts at: {})",
                process.id, level, run_time, self.current_time
            );

            // Execute the process
            process.cpu_burst -= run_time;
            process.time_in_current_level += run_time;
            self.current_time += run_time;

            // Handle process state after execution slice
            if process.cpu_burst == 0 {
                println!("✅ Process {} finished at time {}!", process.id, self.current_time);
            } else if process.time_in_current_level >= self.time_quanta[level] {
                // Rule 4: Demotion. Used up quantum, move down one level.
                let next_level = min(level + 1, self.queues.len() - 1);
                println!("🔻 Process {} demoted to Q{}.", process.id, next_level);
                process.time_in_current_level = 0; // Reset allotment for new level
                self.queues[next_level].push_back(process);
            } else {
                // The process was interrupted by a priority boost before finishing its quantum.
                // Put it back at the front of its current queue so the boost logic sweeps it up.
                self.queues[level].push_front(process);
            }
        }
        println!("\nAll processes finished. Total time: {}", self.current_time);
    }
}

fn main() {
    // Initialize MLFQ with 3 queues. 
    // Q0 has a time slice of 10. Q1 has 20. Q2 has 40.
    // Boost priorities every 50 ticks.
    let mut scheduler = Mlfq::new(vec![10, 20, 40], 50);

    // Add some test processes
    scheduler.add_process(Process::new(1, 15)); // Short job
    scheduler.add_process(Process::new(2, 60)); // Long job
    scheduler.add_process(Process::new(3, 30)); // Medium job

    // Run the scheduler
    scheduler.run();
}