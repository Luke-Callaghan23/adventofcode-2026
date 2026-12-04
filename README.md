Starter project for Advent of Codes.  Easiest way to use is:

`git clone https://github.com/Luke-Callaghan23/advent-of-code_rust_starter.git aoc-<YEAR>`

To create a year-specific AOC folder.  Then:

```
cd aoc-<YEAR>
git remote remove origin
git remote add origin <YOUR GIT URL>
```

To start pushing to your own git.

Then, before pushing anything make sure you run:

```
git rm -r --cached data
git add .
git commit -m "Removed data folder from git"
```

Because AOC does not want their input data shared publicly.

To start run, use:

`cargo run -- --help`

Which will show all options for running each day.
