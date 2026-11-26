# [WIP] Lox in rust

my results from following https://craftinginterpreters.com/ but using Rust (for part1/"jlox" so far, part2/"clox" tbd maybe unsafe rust or zig...). Trying to use a functional style mostly - so I'm not following the exact impl in the book but intend to be able to run lox just the same. making sure I pick choices that will let me stick with the spirit though for each part (not going to rely runtime gc in part 2 etc).

why spend my time on this, when *insert favorite agent* can one shot?
- because I miss actually programming
  - doesn't make sense to go this slow when someone is paying me to do it, but I get a different type of satisfaction from it
- getting better at rust, so that i can better review generated rust more confidently
  - would like to move some python and c++ stuff to rust (i know so original), but currently don't know it well enough to review it myself, at least no in the same way I can for other languages I've used more
- all abstractions are leaky and I'm still convinced actually keeping skills sharp and learning lower level stuff is important - now-a-days I mostly balance a handful of agents and review their output, it's just a different feeling from working like this. maybe this will prove worthless, but like I said I don't buy it

LLM use in this project:
- i'm chatting with them like it's 2022 to help me get unstuck, figure out the idiomatic(ish) ways to do things / find std lib functions etc
- using [zed](https://zed.dev/) as the ide, no llm completion on (really nice ide btw!)

Notes: 
-  if i'm setting myself up for failure but the ast rep was way way cleaner with "recursive" type / matching on varients then in the book with the visitor pattern and a bunch of inheritence - time will tell I guess...
- Update: so far has been nice, about to add environment and probably going to pass around mutable borrow on env instead of exactly following the book. Kind of considering if I should have done that with tokens list instead of returning it all the time, but we'll see.
- Just trying to get it working at first, but I really don't like the environment handling part - moving it out and moving back after etc, maybe because I used box there, going to think about / look up other ways of doing it. At least it follows the java pretty closely with the save, set new, reset to old pattern
- also not sure if I'm abusing Error type to basically get something exception like, but needed to bail and go back up the stack to impl break statements... todo I guess is figure out if that's a reasonable thing to do in rust or if it's hacky

