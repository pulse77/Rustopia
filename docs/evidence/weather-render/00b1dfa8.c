/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Jungle::Init(bool) */

void __thiscall Background_Jungle::Init(Background_Jungle *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float local_50;
  float fStack_4c;
  undefined8 local_48;
  undefined8 uStack_40;
  long local_38;

  lVar1 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
    fVar3 = 0.0;
    fVar5 = (float)*(int *)(lVar2 + 8) * 32.0;
    fVar4 = (float)*(int *)(lVar2 + 0xc) * 32.0;
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = fVar5;
    *(float *)(this + 0x3c) = fVar4;
    fVar6 = fVar3;
  }
  else {
    GetScreenRect();
                    /* try { // try from 00b1e018 to 00c1e023 has its CatchHandler @ 00b1e120 */
    *(undefined8 *)(this + 0x38) = uStack_40;
    *(undefined8 *)(this + 0x30) = local_48;
    fVar5 = *(float *)(this + 0x38);
    fVar4 = *(float *)(this + 0x3c);
                    /* try { // try from 00b1e024 to 00c1e1a3 has its CatchHandler @ 00b1dccc */
    fVar6 = *(float *)(this + 0x30);
    fVar3 = *(float *)(this + 0x34);
  }
  local_50 = (fVar5 - fVar6) / (float)*(int *)(*(long *)(this + 0xa8) + 0x28);
  fStack_4c = (fVar4 - fVar3) / (float)*(int *)(*(long *)(this + 0xa8) + 0x2c);
  (**(code **)(*(long *)this + 0x30))(this,&local_50);
  if (lVar1 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
