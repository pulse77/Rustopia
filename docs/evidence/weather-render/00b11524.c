/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Blocks::Init(bool) */

void __thiscall Background_Blocks::Init(Background_Blocks *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  code *pcVar3;
  int iVar4;
  int iVar5;
  undefined4 local_40;
  undefined4 local_3c;
  long local_38;

  lVar1 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  *(undefined8 *)(this + 0xa4) = 0;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
    iVar4 = *(int *)(lVar2 + 8);
    iVar5 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar4 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar5 * 32.0;
  }
  pcVar3 = *(code **)(*(long *)this + 0x30);
  lVar2 = GetCamera();
  local_40 = *(undefined4 *)(lVar2 + 0x20);
  local_3c = *(undefined4 *)(lVar2 + 0x24);
  (*pcVar3)(this,&local_40);
  GetCamera();
  WorldCamera::GetViewableWorldRect();
  if (lVar1 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
