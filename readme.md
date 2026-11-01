# Lox in rust

my results from following https://craftinginterpreters.com/ but using Rust, and trying to keep it functional

Why spend my time on this, when *insert favorite agent* can one shot?
- because I miss actually programming
  - doesn't make sense to go this slow when someone is paying me to do it, but I get a different type of satisfaction from it
- i want to learn rust, so that i can better review agents rust
  - would like to move some python and c++ stuff to rust, but currently don't know it well enough to review it myself

LLM use in this project:
- i'm chatting with them like it's 2022 to help me get unstuck, figure out the idiomatic(ish) ways to do things / find std lib functions etc
- using zed as the ide, no llm completion on (really nice ide btw!)

TBD if i'm setting myself up for failure but the ast rep was way way cleaner with "recursive" type / matching on varients then in the book with the visitor pattern and a bunch of inheritence - time will tell I guess...

Update: so far has been nice, about to add environment and probably going to pass around mutable borrow on env instead of exactly following the book. Kind of considering if I should have done that with tokens list instead of returning it all the time, but we'll see.
