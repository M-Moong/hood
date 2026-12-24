---
id: files-remove
title: 파일 지우기
order: 7
minutes: 3
---
## 파일 하나 지우기

`rm`으로 지운 파일은 **휴지통에 가지 않습니다**. 실행 전에 `ls`로 대상을 확인하는 습관을 들이세요.

```bash
$ touch old.txt
$ ls
Documents  Downloads  old.txt
$ rm old.txt
$ ls
Documents  Downloads
```

## 폴더는 -r

폴더는 `rm`만으로 지워지지 않습니다. `rm -r`은 폴더 안의 모든 것을 지우므로 특히 조심합니다.

```bash
$ mkdir practice
$ touch practice/memo.txt
$ rm practice
rm: cannot remove 'practice': Is a directory
  → 파일이 아니라 폴더예요.
  → 폴더를 지우려면 rm -r를 쓰세요.
$ rm -r practice
$ ls
Documents  Downloads
```
