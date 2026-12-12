# Language: shell
$ rustc --edition 2024 rc.rs
$ ./rc
owners: 1
owners: 2, value: shared
owners: 1
cell: 6
mutable borrow failed: RefCell already borrowed
count: 2
shared: [1, 2]
alive: true
alive: false
