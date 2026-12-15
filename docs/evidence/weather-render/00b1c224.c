
/* WARNING: Removing unreachable block (ram,0x00b1c3e4) */
/* WarpStar::Init(bool) */

void __thiscall WarpStar::Init(WarpStar *this,bool param_1)

{
  int iVar1;
  undefined4 uVar2;
  float fVar3;
  float local_64;
  float local_60;
  
                    /* catch() { ... } // from try @ 00b1bb88 with catch @ 00b1c25c */
  GetScreenSize();
                    /* catch() { ... } // from try @ 00b1b8f0 with catch @ 00b1c264 */
  GetScreenSize();
  uVar2 = RandomRangeFloat(-8.0,local_60 + 8.0);
  *(undefined4 *)(this + 4) = uVar2;
  uVar2 = RandomRangeFloat(-8.0,local_64 + 8.0);
  *(undefined4 *)(this + 8) = uVar2;
  if (!param_1) {
                    /* catch() { ... } // from try @ 00b1bbb4 with catch @ 00b1c29c */
                    /* catch() { ... } // from try @ 00b1bbd0 with catch @ 00b1c2a4 */
    *(float *)(this + 4) = local_60 + 100.0 + *(float *)(this + 4);
  }
  uVar2 = RandomRangeFloat(0.0,360.0);
  *(undefined4 *)(this + 0x10) = uVar2;
  fVar3 = (float)RandomRangeFloat(0.2,2.0);
  fVar3 = local_60 * 0.0009765625 * fVar3;
  *(float *)(this + 0x14) = fVar3;
  *(float *)(this + 0xc) = fVar3 * -10.0;
  RandomRange(200,0x100);
                    /* catch() { ... } // from try @ 00b1b920 with catch @ 00b1c31c */
  iVar1 = 0xff;
  if ((int)(*(float *)(this + 0x14) * 255.0) < 0x100) {
    iVar1 = (int)(*(float *)(this + 0x14) * 255.0);
  }
  uVar2 = RandomRange(0,4);
  switch(uVar2) {
  case 0:
                    /* catch() { ... } // from try @ 00b1b96c with catch @ 00b1c354 */
    iVar1 = iVar1 + -0x3800;
    break;
  case 1:
                    /* catch() { ... } // from try @ 00b1bc44 with catch @ 00b1c35c */
    iVar1 = iVar1 + -0x37003800;
    break;
  case 2:
    iVar1 = iVar1 + -0x373800;
    break;
  case 3:
    iVar1 = iVar1 + -0x37000100;
    break;
  case 4:
    iVar1 = iVar1 + -0x100;
    break;
  default:
    goto switchD_00b1c34c_default;
  }
  *(int *)(this + 0x1c) = iVar1;
switchD_00b1c34c_default:
                    /* catch() { ... } // from try @ 00b1b9e0 with catch @ 00b1c394 */
                    /* catch() { ... } // from try @ 00b1b9fc with catch @ 00b1c39c */
  uVar2 = RandomRange(0,7);
  *(undefined4 *)this = uVar2;
  uVar2 = RandomRangeFloat(-90.0,90.0);
  *(undefined4 *)(this + 0x18) = uVar2;
  return;
}

