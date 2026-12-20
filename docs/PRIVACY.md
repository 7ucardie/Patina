# Privacy and the GDPR (AVG)

What the suite reads, what it keeps and what leaves the Mac, and what that means for someone who has
to answer for it. This page is not legal advice: it gives the facts a privacy officer needs, and says
where to look.

## Who has to do what

A data protection impact assessment (DPIA) is the duty of whoever decides to process personal data
with a tool, not of the tool's maker.

| You are | The GDPR | A DPIA |
| --- | --- | --- |
| Looking at your own Mac | Not in scope: purely personal use | No |
| An organisation looking at its own servers, with no person's activity in view | In scope where the data relates to people | Usually not; decide and write down why |
| An organisation looking at a Mac or devbox that an employee works on | In scope | Expect to need one: see below |

The Dutch authority's list of processing that requires a DPIA
([Staatscourant 2019, 64418](https://zoek.officielebekendmakingen.nl/stcrt-2019-64418.pdf)) names
large-scale processing or systematic monitoring of the activities of employees, with checking e-mail
and internet use as an example. Processes, connections and an AI agent's sessions on a colleague's
machine say what that colleague did and when. Other countries' authorities keep lists of their own.

## What the suite does about it

| Principle | In the suite |
| --- | --- |
| Data minimisation | A process's environment is never read. `redline-cli` shows command lines only with `--args`, and neither Lookout nor AI mode passes it. A Redline recording stores command lines only when Include command lines is ticked. Scout's Follow and Relay see metadata, never the contents of traffic or files |
| No central store | No management node, no agent that always runs, no account. Each app answers when opened; Lookout asks another machine over your own ssh when you look and leaves nothing running there |
| Purpose limitation | AI mode is off at every start, shares only the kinds that were ticked, and offers reads, never an action |
| A person decides | Contain asks before every action, keeps a journal with Undo, and has no tool an AI can call |
| Little leaves the Mac | Patina reaches GitHub for updates, installs and its catalog, and nothing else; the update check can be turned off. Nothing about what the apps saw is sent anywhere |

## Where the risk is

- **Lookout.** It shows another machine. If a person works on that machine, this is the clearest case
  for a DPIA.
- **Scout's Follow and Redline's recordings.** They follow a process over time, and a recording is a
  file that can be passed on. Decide who may make one, of what, and how long it is kept.
- **AgentsView.** The suite links to it and reads nothing from it but the address of its page. What
  AgentsView shows are transcripts: what a person typed to an agent, sometimes with passwords or a
  client's data. That is AgentsView's processing, and it belongs in the same assessment.
- **AI mode.** What is shared goes to the AI tool that asked, and from there to that tool's provider.
  Tick only what that provider may receive.
- **Contain's journal.** It records which process, file or address was acted on and when.

## For a DPIA

What an assessment asks, with the suite's side of each answer. The rest is yours: the purpose, the
legal basis, who is told, and how long.

1. **What is processed?** Process names, paths, users, start times, CPU and memory; connections with
   remote hosts and byte counts; startup items; folder sizes; project folders and the times of AI
   sessions in them. On request: command lines, open files, a stack sample.
2. **Whose data?** The person who works on the machine, and anyone named in a path or host name.
3. **Why, and is there a lighter way?** Write down the question (an incident, a slow machine, a
   licence check) and look only for as long as it takes to answer it. Looking together with the person
   whose machine it is, is the lightest way.
4. **Who can see it?** Whoever can open the app on that Mac, or reach the machine over ssh for Lookout.
   The suite adds no access of its own.
5. **Where is it kept?** Nowhere, unless you make a recording, an export, or act through Contain. Those
   files are on the Mac of whoever made them.
6. **What limits the risk?** The table above; plus telling people beforehand, a written purpose, and
   no standing monitoring.

If the assessment finds a high risk that cannot be brought down, the authority has to be consulted
before the processing starts.
