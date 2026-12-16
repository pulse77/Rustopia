/* WARNING: Removing unreachable block (ram,0x00b2c364) */
/* Haze::Init(Background_Haze*, bool) */

void __thiscall Haze::Init(Haze *this,Background_Haze *param_1,bool param_2)

{
  int iVar1;
  undefined4 uVar2;
  float fVar3;
  float local_6c;
  float local_64;
  float local_60;

  *(Background_Haze **)(this + 0x30) = param_1;
  iVar1 = Random(2);
  this[0x29] = (Haze)(iVar1 == 0);
  GetScreenSize();
  fVar3 = 0.0;
  uVar2 = RandomRangeFloat(0.0,local_60);
  *(undefined4 *)(this + 0x10) = uVar2;
  GetScreenSize();
  GetScreenSize();
  uVar2 = RandomRangeFloat(local_64 * -0.25,local_6c);
  *(undefined4 *)(this + 0x14) = uVar2;
                    /* catch() { ... } // from try @ 00b2bec4 with catch @ 00b2c288 */
  uVar2 = RandomRangeFloat(*(float *)(param_1 + 0x9c) * 0.5,*(float *)(param_1 + 0x9c));
  *(undefined4 *)this = uVar2;
  uVar2 = RandomRangeFloat(*(float *)(param_1 + 0xa0) * 0.5,*(float *)(param_1 + 0xa0));
  *(undefined4 *)(this + 4) = uVar2;
  uVar2 = RandomRangeFloat(*(float *)(param_1 + 0xa4) * 0.5,*(float *)(param_1 + 0xa4));
  *(undefined4 *)(this + 8) = uVar2;
                    /* catch() { ... } // from try @ 00b2c00c with catch @ 00b2c2c0 */
  uVar2 = RandomRangeFloat(-50.0,50.0);
  *(undefined4 *)(this + 0x18) = uVar2;
  uVar2 = RandomRangeFloat(-10.0,10.0);
  *(undefined4 *)(this + 0x1c) = uVar2;
  uVar2 = RandomRangeFloat(2.0,10.0);
  *(undefined4 *)(this + 0x20) = uVar2;
  if (param_2) {
                    /* catch() { ... } // from try @ 00b2c050 with catch @ 00b2c2f8 */
    fVar3 = (float)RandomRangeFloat(0.0,1.0);
  }
  *(float *)(this + 0xc) = fVar3;
  if (this[0x29] != (Haze)0x0) {
    *(float *)(this + 0xc) = fVar3 * 0.5;
  }
  iVar1 = Random(2);
                    /* catch() { ... } // from try @ 00b2bdd8 with catch @ 00b2c330 */
  this[0x28] = (Haze)(iVar1 == 1);
                    /* catch() { ... } // from try @ 00b2bdec with catch @ 00b2c334 */
  uVar2 = RandomRangeFloat(0.5,1.0);
  *(undefined4 *)(this + 0x24) = uVar2;
                    /* catch() { ... } // from try @ 00b2be00 with catch @ 00b2c33c */
  return;
}
