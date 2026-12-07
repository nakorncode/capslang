---
id: 01
status: done
blocked_by: []
owns: [assets/capslang.ico, logos/capslang/exports]
verify: node -e "const b=require('fs').readFileSync('assets/capslang.ico');const n=b.readUInt16LE(4);if(b.readUInt16LE(2)!==1||n!==7)process.exit(1);console.log('entries',n)"
test_first: false
---

# Rebuild the icon with a transparent background

## Goal

The icon file is transparent and the transparent pictures are kept.

## Acceptance

- [x] assets/capslang.ico has seven entries and a transparent corner at 256 and 32 pixels.
- [x] logos/capslang/exports holds the transparent pictures at the seven sizes.

## Notes

Render with the transparent option, assemble with the one-off icon script outside the repository, and prove the alpha with a bitmap read.

## Evidence

```text
$ node -e "const b=require('fs').readFileSync('assets/capslang.ico');const n=b.readUInt16LE(4);if(b.readUInt16LE(2)!==1||n!==7)process.exit(1);console.log('entries',n)"
entries 7
exit 0
```

