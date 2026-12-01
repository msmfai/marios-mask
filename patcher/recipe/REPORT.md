# Current recipe report

These recipes were generated from the Mario's Mask Beta 1.1.0 release candidate: Lite and
Prerelease at 20 and 30 fps. Each rebuilds its game's uncompressed image; the
builder then packs the cartridge (see FORMAT.md).

| Recipe | MM origin | SM64 origin | OoT origin | Literal origin | Image bytes | Recipe bytes |
|---|---:|---:|---:|---:|---:|---:|
| lite-20 | 47,769,623 | 7,642,894 | 5,118,744 | 20,078,019 | 80,609,280 | 19,603,918 |
| lite-30 | 45,871,933 | 7,654,661 | 7,700,587 | 21,610,323 | 82,837,504 | 21,826,626 |
| prerelease-20 | 47,767,879 | 7,640,254 | 5,117,277 | 20,083,870 | 80,609,280 | 19,606,175 |
| prerelease-30 | 45,870,416 | 7,653,918 | 7,701,020 | 21,612,150 | 82,837,504 | 21,828,325 |

- `lite-20`: image SHA-256 `806594a6e40edd88893aaf9c764aced518900b1b44cf894c3d4f31c33a569b13`; ROM SHA-1 `73ba2f980a90fa903a6c99dbcee9a73eb6de7fe6`, SHA-256 `f30122938424fda9eac0edea941e262df631ea619f534016a005430641448927`; literal payload SHA-256 `3ad2a33dba9d3f784622a67eccf71cc157227b7c7f8409fe7ded699bb94ba965`
- `lite-30`: image SHA-256 `8999cbea261882a3e51d932dc404f621638b05011be31db00a77bc6c824a7984`; ROM SHA-1 `764609ba436593a840678fef0d7a3f83171a4bbe`, SHA-256 `67f886b283dbb4933d36fe115147dc372fa9077f85bc2ddef1d78663ff28f596`; literal payload SHA-256 `a3885b3d54203257925d5d62a360505cfe5b9f66847ae47ba74c1b98705e3a5c`
- `prerelease-20`: image SHA-256 `f95655206fb547a9ee3aec293ee7a43f750d540fbda728c780ef82c75fb192e4`; ROM SHA-1 `8c5be25d2ae799bceb83dc780711c6d4b190d5d0`, SHA-256 `6b0a5e9bdd59558842df71b365a01d22580916eea4d81a29da4b5f7f23fc60a7`; literal payload SHA-256 `42a5fc6e0804ab7386cc27d177c5229aaaa838866caa593d4e74698237137935`
- `prerelease-30`: image SHA-256 `16a1e8ba41aaaa8f706676dcc22e6b1937a9f0c9fe3e44df8eab78c4457622fb`; ROM SHA-1 `4e9169676ed7c2d80a0de78be507d05d03a9116a`, SHA-256 `67d6998dd49032cbfbc0515f75a350ef3c6f3bbb0fad8f5e2749290472ae898e`; literal payload SHA-256 `143837234c9da4f0e789ac5bd8286aa96d69fde6659d67c2a88f53e1721ea9b3`
