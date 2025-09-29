# The Ten Digit Conundrum

Today, I was set an intersting challenge by a friend:

> Construct a ten digit number.
> The first digit is the number of 0s in it, the second digit is the number of 1s in it, the third digit is the number of 2s in it and so on.
> I am using the process of elimination.
>
> I have come up with a number.
> Is it unique? I think it has got to be!

and I realised I could write some code to solve this.

## Installation

You can see the solutions I've found by choosing a branch then running this from the project root:

```bash
cargo run --release
```

## Solutions

I've split my solutions by branch. They both share the same logic for validating whether a sequence of numbers is a valid solution. It's so small I'll put it here.

```rust
#[derive(Default)]
struct DigitVerifier {
    true_counts: [usize; 10],
    expected_counts: [usize; 10],
}
impl DigitVerifier {
    fn verify(&mut self, digits: &[usize]) -> bool {
        self.true_counts.fill(0);
        self.expected_counts.fill(0);

        for (ind, &digit) in digits.iter().enumerate() {
            self.true_counts[digit] += 1;
            self.expected_counts[ind] = digit;
        }

        self.true_counts == self.expected_counts
    }
}
```

I'm pretty sure that could be made even faster by checking for errors in the `true`/`expected` counts as you iterate,
and avoid the array comparison at the end,
but this part of the code wasn't the bottleneck.

> [!NOTE]
> I learned something really useful here! Originally, I generated the `true_counts` and `expected_counts` vectors new each time I ran `verify`.
>This was pretty fast, but when I *re-used* the vectors for every run with this `struct`,
>and filled them with zeros to reset,
>the execution time **halved**.
>Probably obvious in retrospect, but seeing the difference really hammered home the importance of careful memory use!

Where the solutions differ is how the possible candidate sequences are filtered, from the maximum 10_000_000_000 possible candidates to something more manageable!

### `main`

In the `main` branch, you can see an almost completely naïve brute-force approach to the solution,
which searches all cartesian products of the digits 0-6 to make up a 10 digit number,
on the heuristic that solutions shouldn't contain a number >= 7

This wasn't based on anything rigorous, it was a hunch we had from some early testing.
You can increase the number to 9,
to try all possible combinations,
but that bumps the runtime from ~25 seconds to 15 minutes.

### `only_valid_queries`

In the `only_valid_queries` branch you will find a much more specific solution,
built on the premise that to be viable solutions must have digits that sum to 10,
as the digits also describe the number of each digit type present in the number.
Thus, by recursively generating all possible sequences of length 10 made of digits between 0 and 9 we can try all viable candidate.
Crucially, there's only ~92_000 of them so it's really fast!

### The Answer

This code finds that the only valid solution to this puzzle is `6210001000`.
Pretty curious, eh?
