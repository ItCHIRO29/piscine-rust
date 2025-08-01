pub mod mall;
pub use mall::*;
use std::collections::HashMap;

/********************** */

pub fn biggest_store(m: &Mall) -> (&String, &Store) {
    let mut res: Option<(&String, &Store)> = None;

    for (_, floor) in m.floors.iter() {
        for (str_name, store) in floor.stores.iter() {
            res = match res {
                Some((_, current_store)) => {
                    if store.square_meters > current_store.square_meters {
                        Some((str_name, store))
                    } else {
                        res
                    }
                }
                None => Some((str_name, store)),
            };
        }
    }

    res.expect("No stores found in mall")
}

pub fn highest_paid_employee(m: &Mall) -> Vec<(&String, &Employee)> {
    let mut all: Vec<(&String, &Employee)> = vec![];
    let mut max_salary = 0.0;

    for floor in m.floors.values() {
        for (store_name, store) in floor.stores.iter() {
            for employee in &store.employees {
                if employee.1.salary > max_salary {
                    max_salary = employee.1.salary;
                    all.clear();
                    all.push((store_name, employee.1));
                } else if employee.1.salary == max_salary {
                    all.push((store_name, employee.1));
                }
            }
        }
    }

    all
}

pub fn nbr_of_employees(m: &Mall) -> usize {
    // todo!()
    let all_employees: Vec<(String, Employee)> = m
        .floors
        .iter()
        .flat_map(|(_, floor)| floor.stores.iter())
        .flat_map(|(_, store)| store.employees.iter())
        .map(|(name, emp)| (name.clone(), emp.clone()))
        .collect();
    let len: usize = m.guards.len();

    len + all_employees.len()
}

pub fn check_for_securities(m: &mut Mall, guards: HashMap<String, Guard>) {
    let total_size = m.floors.values().map(|f| f.size_limit).sum::<u64>();

    let total_areas = total_size / 200;
    let needed = total_areas as usize - m.guards.len();

    guards.into_iter().take(needed).for_each(|(name, guard)| {
        m.hire_guard(name, guard);
    });
}

pub fn cut_or_raise(mall: &mut Mall) {
    for floor in mall.floors.values_mut() {
        for store in floor.stores.values_mut() {
            for employee in store.employees.values_mut() {
                let (start, end) = employee.working_hours;
                let hours = end.saturating_sub(start);

                if hours >= 10 {
                    // employee.salary *= 1.10; // Raise 10%
                    employee.raise(employee.salary * 0.1);
                } else {
                    employee.cut(employee.salary * 0.1);
                    // employee.salary *= 0.90; // Cut 10%
                }
            }
        }
    }
}
