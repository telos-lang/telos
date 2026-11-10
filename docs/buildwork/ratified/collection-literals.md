```md
                 []                         {}
                 │                          │
       ┌─────────┴─────────┐       ┌────────┴──────────┐
       │                   │       │                   │
    sequences           <args>   structural        <args>
       │                   │       context             │
       │                   │       │                   │
 List / Array /        arity 1   Record /          arity 1
 Vector / MutVector       │      Set / Map            │
                          │      MutSet/MutMap          │
                       Array                           Set
                          │                             │
                      arity 2                       arity 2
                          │                             │
                       Vector                          Map
                          │                             │
                  `mut` counterpart             `mut` counterpart
                          │                             │
                     MutVector                  MutSet / MutMap
```