# Evidence of task 01

```text
$ node -e "const b=require('fs').readFileSync('assets/capslang.ico');const n=b.readUInt16LE(4);if(b.readUInt16LE(2)!==1||n<5)process.exit(1);console.log('entries',n)"
entries 7
exit 0
```
