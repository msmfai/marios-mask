# Current recipe report

These recipes were generated from the Mario's Mask Beta 1.2.0 release candidate: Lite and
Prerelease at 20 and 30 fps. Each rebuilds its game's uncompressed image; the
builder then packs the cartridge (see FORMAT.md).

| Recipe | MM origin | SM64 origin | OoT origin | Literal origin | Image bytes | Recipe bytes |
|---|---:|---:|---:|---:|---:|---:|
| lite-20 | 47,772,200 | 7,709,128 | 5,121,521 | 20,137,503 | 80,740,352 | 19,672,286 |
| lite-30 | 45,877,600 | 7,659,997 | 7,625,639 | 21,674,268 | 82,837,504 | 21,894,269 |
| prerelease-20 | 47,770,374 | 7,704,475 | 5,124,539 | 20,140,964 | 80,740,352 | 19,674,311 |
| prerelease-30 | 45,881,346 | 7,661,074 | 7,623,666 | 21,671,418 | 82,837,504 | 21,896,347 |

- `lite-20`: image SHA-256 `146861cf9c9193276657d849d909fe49e054dab8f105ad3701beebba24b2235e`; ROM SHA-1 `43d47131b1f0dc695c7c55ffafb2e63d5275cdd1`, SHA-256 `ac62c2ce35678bd14dc39c48fa583033f2e8efaae2be6ca4c59585c03d75212e`; literal payload SHA-256 `6e8b8b97e5bd0860cbe837df35eefa738ed01907f4d8f21a60b65d24b3d257b8`
- `lite-30`: image SHA-256 `7b068265220aa34ced720d049c48537610b0ec3e63216044f62be221c7202763`; ROM SHA-1 `544ec333a4be6c1045e298b10b251ea5cab76477`, SHA-256 `4329158a689064a0e7b9f941131374d131756be7581283553daa56a0dfd2ab97`; literal payload SHA-256 `f6cb1d6043d26bd8d73b060cfa7f0ec8a71397ee1f113aaaad802f4a3dacf523`
- `prerelease-20`: image SHA-256 `4dcc5e8ca076a01086c07d11530d50904ce4a0445a8b80a8ba864b7c9896ed5b`; ROM SHA-1 `12eace48a280172ea4bb61b77404fa984d36a695`, SHA-256 `80a1d5841c616cb6d909dc2c6cf66123ff5ccc56b28907c99546c2c51f554686`; literal payload SHA-256 `452301663c2c87a324df92494356a2a4722c2383959c718abf3cbd3b008c27b7`
- `prerelease-30`: image SHA-256 `8e05d51668b67ddc57228c241b64cadd4a92598213b9e6276dde72ede378e6cc`; ROM SHA-1 `71d215d045565c38217103edd0a20907bf58eac5`, SHA-256 `445271da6bf3b1d25b5b6dda87181bfbb6891855eb55078e2cdd9c3372358559`; literal payload SHA-256 `6bc029482a76a39282b3e90fb2c12a60f1d03f3a198a11fe9fbe138b3c055bf6`
