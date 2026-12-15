/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Bountiful::Init(bool) */

void __thiscall Background_Bountiful::Init(Background_Bountiful *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  Background_Clouds *this_01;
  int iVar3;
  int iVar4;
  float local_50;
  float fStack_4c;
  float local_48;
  float fStack_44;
  float local_40;
  float fStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  long local_28;

  lVar1 = ___stack_chk_guard;
  local_28 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
    iVar3 = *(int *)(lVar2 + 8);
    iVar4 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    this_01 = *(Background_Clouds **)(this + 0xa0);
    *(float *)(this + 0x38) = (float)iVar3 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar4 * 32.0;
    iVar3 = 0x32;
  }
  else {
    GetScreenRect();
    this_01 = *(Background_Clouds **)(this + 0xa0);
    iVar3 = 0x14;
    *(undefined8 *)(this + 0x38) = uStack_30;
    *(undefined8 *)(this + 0x30) = local_38;
    *(float *)(this + 0x3c) = *(float *)(this + 0x3c) * 1.25;
  }
  Background_Clouds::InitClouds(this_01,iVar3);
  GetScreenRect();
  local_50 = (local_40 - local_48) * 0.0009765625;
  fStack_4c = (fStack_3c - fStack_44) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_50);
  if (lVar1 == local_28) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
