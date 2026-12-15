/* WARNING: Removing unreachable block (ram,0x00c0bfd4) */
/* TreasureHaze::Init(Background_Treasure*, bool, int) */

void __thiscall
TreasureHaze::Init(TreasureHaze *this,Background_Treasure *param_1,bool param_2,int param_3)

{
  int iVar1;
  undefined8 uVar2;
  undefined4 uVar3;
  float fVar4;
  float local_c4;
  float local_bc;
  float local_b4;
  float local_ac;
  float local_a4;
  float local_9c;
  float local_94;
  float local_8c;
  float local_84;
  float local_7c;
  float local_74;
  float local_70;

  *(int *)(this + 0x34) = param_3;
  *(Background_Treasure **)(this + 0x38) = param_1;
  iVar1 = Random(2);
  this[0x31] = (TreasureHaze)(iVar1 == 0);
  uVar2 = *(undefined8 *)(param_1 + 0x110);
  *(int *)this = (int)uVar2;
  *(int *)(this + 4) = (int)((ulong)uVar2 >> 0x20);
  uVar3 = *(undefined4 *)(param_1 + 0x118);
  *(undefined8 *)(this + 0x10) = 0x3f00000000000000;
  *(undefined4 *)(this + 8) = uVar3;
  uVar3 = RandomRangeFloat(2.0,10.0);
  *(undefined4 *)(this + 0x28) = uVar3;
  GetScreenSize();
  uVar3 = RandomRangeFloat(0.0,local_70);
  *(undefined4 *)(this + 0x18) = uVar3;
  GetScreenSize();
  GetScreenSize();
  GetScreenSize();
  GetScreenSize();
  uVar3 = RandomRangeFloat(local_74 + local_7c / -3.0,local_84 + local_8c / -6.0);
  *(undefined4 *)(this + 0x1c) = uVar3;
  if (param_3 - 10U < 10) {
    GetScreenSize();
    GetScreenSize();
    GetScreenSize();
    GetScreenSize();
    uVar3 = RandomRangeFloat(local_94 + (local_9c / 12.0) * -3.0,local_a4 - local_ac / 12.0);
    *(undefined4 *)(this + 0x1c) = uVar3;
    *(undefined8 *)this = 0x3f66e6e73f34b4b5;
    *(undefined4 *)(this + 8) = 0x3f70f0f1;
    *(undefined4 *)(this + 0x14) = 0x3e99999a;
  }
  else if (param_3 - 0x14U < 10) {
    GetScreenSize();
    GetScreenSize();
    GetScreenSize();
    uVar3 = RandomRangeFloat(local_b4 + local_bc / -6.0,local_c4);
    *(undefined4 *)(this + 0x1c) = uVar3;
    *(undefined4 *)(this + 0x14) = 0x3e99999a;
  }
  fVar4 = *(float *)(this + 0x10);
  if (param_2) {
    fVar4 = (float)RandomRangeFloat(fVar4,*(float *)(this + 0x14));
  }
  *(float *)(this + 0xc) = fVar4;
  iVar1 = Random(2);
  this[0x30] = (TreasureHaze)(iVar1 == 1);
  uVar3 = RandomRangeFloat(0.5,1.0);
  *(undefined4 *)(this + 0x2c) = uVar3;
  uVar3 = RandomRangeFloat(-50.0,50.0);
  *(undefined4 *)(this + 0x20) = uVar3;
  uVar3 = RandomRangeFloat(-10.0,10.0);
  *(undefined4 *)(this + 0x24) = uVar3;
  return;
}
