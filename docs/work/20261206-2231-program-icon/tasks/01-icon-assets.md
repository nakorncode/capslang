---
id: 01
status: done
blocked_by: []
owns: [assets/capslang.ico, logos]
verify: node -e "const b=require('fs').readFileSync('assets/capslang.ico');const n=b.readUInt16LE(4);if(b.readUInt16LE(2)!==1||n<5)process.exit(1);console.log('entries',n)"
test_first: false
---

# Icon file and logo sources

## Goal

The logo sources are in the repository and assets/capslang.ico holds the logo at all the sizes.

## Acceptance

- [x] logos/capslang holds the five variants and their previews.
- [x] assets/capslang.ico is an icon file with at least 5 entries, built from variant-05-bubble-flat.svg.

## Notes

Rendered with the logo-design renderer, assembled with a one-off script outside the repository.

## Evidence

```text
$ node -e "const b=require('fs').readFileSync('assets/capslang.ico');const n=b.readUInt16LE(4);if(b.readUInt16LE(2)!==1||n<5)process.exit(1);console.log('entries',n)"
entries 7
exit 0
```

