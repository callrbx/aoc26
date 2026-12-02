The approach is to parse every ID, sort the whole list, and run-length encode it into `(id, count)` pairs. After that, both parts are just two sorts of the small table of distinct IDs. Parsing is a single byte pass that accumulates digit runs into `u64`, so it never allocates per number. The `Vec` is pre-sized from the input length, so it grows at most once.

Sorting the IDs first makes counting trivial. Equal IDs sit next to each other, so one linear scan finds each run's length. The sort dominates the cost, but `sort_unstable` on plain integers is very quick, and the number of distinct IDs is far smaller than the number of lines, so the two final sorts over the count table are cheap.

Part 1 sorts by count descending and Part 2 by count ascending. Both use the ID as a tie-break, so the output is deterministic. The puzzle text doesn't say how ties should be handled, so this is an assumption I made, not something the statement guarantees. I multiply in `u128` so that the product can't overflow for any `u64` IDs.

If I weren't locked in, I'd try a few things. A hash map counter might beat sorting when there are many distinct IDs. I'd also consider `select_nth_unstable` for the top three instead of a full sort of the count table, and a radix sort if the IDs are bounded. I'd measure each one before committing, though, since the input is small enough that allocation and branch behaviour could matter more than asymptotics.

I didn't have any earlier versions that were wrong or broke a rule. The first version I wrote was the locked one.
