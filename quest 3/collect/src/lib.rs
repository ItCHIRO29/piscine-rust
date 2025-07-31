pub fn bubble_sort(arr: &mut [i32]) {
    for _i in 0..arr.len() - 1 {
        for j in 0..arr.len() - 1{
            if arr[j] > arr[j + 1] {
                arr.swap(j + 1, j)
                // arr[j+1] = arr[j];
                //break
            } 
        }
    }
}