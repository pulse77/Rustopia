/* Haze::Update(float) */

void __thiscall Haze::Update(Haze *this,float param_1)

{
  int iVar1;
  undefined4 uVar2;
  long lVar3;
  Haze *pHVar4;
  Haze *pHVar5;
  float fVar6;
  float fVar7;
  float fVar8;

                    /* try { // try from 00b2c580 to 00c2c593 has its CatchHandler @ 00b2d0e4 */
  if (this[0x2a] == (Haze)0x0) {
    return;
  }
                    /* try { // try from 00b2c594 to 00c2c5a3 has its CatchHandler @ 00b2d0ec */
  fVar6 = *(float *)(this + 0x20);
  *(float *)(this + 0x20) = fVar6 - param_1;
                    /* try { // try from 00b2c5a4 to 00c2c607 has its CatchHandler @ 00b2c548 */
  if (fVar6 - param_1 <= 0.0) {
    fVar6 = *(float *)(this + 0xc) + param_1 * -0.25;
    *(float *)(this + 0xc) = fVar6;
    if (fVar6 <= 0.0) {
                    /* try { // try from 00b2c608 to 00c2c613 has its CatchHandler @ 00b2d138 */
      Init(this,*(Background_Haze **)(this + 0x30),false);
    }
  }
  else {
    fVar6 = *(float *)(this + 0xc);
    if (this[0x29] == (Haze)0x0) {
                    /* try { // try from 00b2c618 to 00c2c627 has its CatchHandler @ 00b2d140 */
      if (fVar6 < 1.0) {
        fVar6 = param_1 * 0.25 + fVar6;
                    /* try { // try from 00b2c628 to 00c2c653 has its CatchHandler @ 00b2c548 */
        *(float *)(this + 0xc) = fVar6;
      }
      if (fVar6 <= 1.0) goto LAB_00b2c63c;
      uVar2 = 0x3f800000;
    }
    else {
      if (fVar6 < 0.5) {
        fVar6 = param_1 * 0.25 + fVar6;
        *(float *)(this + 0xc) = fVar6;
      }
      if (fVar6 <= 0.5) goto LAB_00b2c63c;
      uVar2 = 0x3f000000;
    }
    *(undefined4 *)(this + 0xc) = uVar2;
  }
LAB_00b2c63c:
  iVar1 = Random(3);
  if (iVar1 == 0) {
                    /* try { // try from 00b2c6bc to 00c2c6cf has its CatchHandler @ 00b2d250 */
    fVar6 = (float)RandomRangeFloat(param_1 * -0.125,param_1 * 0.125);
    fVar6 = fVar6 + *(float *)this;
                    /* try { // try from 00b2c6d0 to 00c2c6df has its CatchHandler @ 00b2d258 */
    *(float *)this = fVar6;
    lVar3 = *(long *)(this + 0x30);
    fVar7 = *(float *)(lVar3 + 0x9c);
    fVar8 = fVar7 * 0.5;
    if (fVar6 < fVar8) {
      *(float *)this = fVar8;
      fVar6 = fVar8;
    }
    if (fVar7 < fVar6) {
      *(float *)this = fVar7;
    }
  }
  else if (iVar1 == 1) {
                    /* try { // try from 00b2c700 to 00c2c713 has its CatchHandler @ 00b2d2a0 */
    fVar6 = (float)RandomRangeFloat(param_1 * -0.125,param_1 * 0.125);
                    /* try { // try from 00b2c718 to 00c2c71b has its CatchHandler @ 00b2d2a8 */
    fVar6 = fVar6 + *(float *)(this + 4);
    *(float *)(this + 4) = fVar6;
    lVar3 = *(long *)(this + 0x30);
                    /* try { // try from 00b2c72c to 00c2c73f has its CatchHandler @ 00b2d2e0 */
    fVar7 = *(float *)(lVar3 + 0xa0);
    fVar8 = fVar7 * 0.5;
    if (fVar6 < fVar8) {
      *(float *)(this + 4) = fVar8;
      fVar6 = fVar8;
    }
                    /* try { // try from 00b2c744 to 00c2c75b has its CatchHandler @ 00b2d1d8 */
    if (fVar7 < fVar6) {
      *(float *)(this + 4) = fVar7;
    }
  }
  else {
                    /* try { // try from 00b2c654 to 00c2c667 has its CatchHandler @ 00b2d188 */
    if (iVar1 == 2) {
                    /* try { // try from 00b2c668 to 00c2c677 has its CatchHandler @ 00b2d190 */
      fVar6 = (float)RandomRangeFloat(param_1 * -0.125,param_1 * 0.125);
                    /* try { // try from 00b2c678 to 00c2c6a7 has its CatchHandler @ 00b2c548 */
      fVar6 = fVar6 + *(float *)(this + 8);
      *(float *)(this + 8) = fVar6;
      lVar3 = *(long *)(this + 0x30);
      fVar7 = *(float *)(lVar3 + 0xa4);
      fVar8 = fVar7 * 0.5;
      if (fVar6 < fVar8) {
        *(float *)(this + 8) = fVar8;
        fVar6 = fVar8;
      }
      if (fVar7 < fVar6) {
        *(float *)(this + 8) = fVar7;
                    /* try { // try from 00b2c6a8 to 00c2c6bb has its CatchHandler @ 00b2d248 */
      }
    }
    else {
      lVar3 = *(long *)(this + 0x30);
    }
  }
  if (*(char *)(lVar3 + 0x11c) != '\0') {
    fVar6 = *(float *)this;
                    /* try { // try from 00b2c76c to 00c2c77f has its CatchHandler @ 00b2d2e8 */
    if (fVar6 < *(float *)(this + 4)) {
      *(float *)(this + 4) = fVar6;
    }
    if (fVar6 < *(float *)(this + 8)) {
                    /* try { // try from 00b2c780 to 00c2c797 has its CatchHandler @ 00b2d210 */
      *(float *)(this + 8) = fVar6;
    }
  }
  pHVar4 = this + 0x18;
  *(float *)(this + 0x10) = *(float *)(this + 0x10) + *(float *)pHVar4 * param_1;
  pHVar5 = this + 0x1c;
                    /* try { // try from 00b2c7b4 to 00c2c7df has its CatchHandler @ 00b2d130 */
  *(float *)(this + 0x14) = *(float *)(this + 0x14) + *(float *)pHVar5 * param_1;
  fVar6 = (float)RandomRangeFloat(-param_1,param_1);
  *(float *)pHVar4 = fVar6 + *(float *)pHVar4;
  fVar6 = (float)RandomRangeFloat(-param_1,param_1);
                    /* try { // try from 00b2c7e4 to 00c2c7f7 has its CatchHandler @ 00b2d328 */
  *(float *)pHVar5 = fVar6 + *(float *)pHVar5;
                    /* try { // try from 00b2c7f8 to 00c2c80b has its CatchHandler @ 00b2d32c */
  ForceRange((float *)pHVar4,-50.0,50.0);
  ForceRange((float *)pHVar5,-10.0,10.0);
  fVar6 = *(float *)(*(Background_Haze **)(this + 0x30) + 0x24);
                    /* try { // try from 00b2c81c to 00c2c82f has its CatchHandler @ 00b2d334 */
  if ((*(float *)(this + 0x14) <= fVar6) && (fVar6 * -0.5 <= *(float *)(this + 0x14))) {
                    /* try { // try from 00b2c83c to 00c2c847 has its CatchHandler @ 00b2d33c */
    return;
  }
  Init(this,*(Background_Haze **)(this + 0x30),false);
  return;
}
