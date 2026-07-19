# John-College-Task-CLI
## Introduction
JCT-CLI is a program use to manage task schedule per cycle with structure of `Work -> Hobby -> Game`.
## How it work
### Cycle
Cycle describe a process of vector of tasks. It will always start with Work task.
### Tasks
User can added as many tasks as they desire all will be selected by JCT based on priority and urgency.
#### Structure
```
Task
- ID
- Name
- Desc.
- Type (Study/Hobby/Game)
- Due date (none if Game)
- Priority
- Parent Task ID
- Create Datatime
- Session Start
- Session End
```
```
```
### Fetching Task -g
1. Once JCT-CLI is called, it will access the appdata to see user last access and current task to determine whether to renew cycle or fetch the last cycle.
2. it will calculate which task to fetch based on user current task's type and priority, or if user have unfinished tasks.
3. then tasked will be fetched.
### Finishing Task -f
1. It will asked for confirmation.
2. Then task will be updated and archived, with session end and start times.
3. if the task was Work or Hobby it will asked whether to continue another task with the same type, next type or simply next sibling tasks.
4. It will running new tasks.
### Adding Task -a
1. JCT-CLI will asked to filled in the parameter, update created data and if this task is related to any parent task.
2. add tasks as JCT-CLI access appdata.
### Deleting Task -r
1. As for which task name or id to be deleted.
2. Asked for confirmation.
3. Delete the task.
## Dependency
- datetime
- argrument
- beautiful cli
- fastfetch
