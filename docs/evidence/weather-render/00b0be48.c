/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_NightSnow::Init(bool) */

void __thiscall Background_NightSnow::Init(Background_NightSnow *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  GameLogicComponent *this_00;
  long lVar3;
  code *pcVar4;
  int iVar5;
  int iVar6;
  undefined8 local_80;
  undefined8 uStack_78;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined4 local_58;
  undefined8 local_50;
  undefined8 uStack_48;
  undefined4 local_40;
  undefined4 local_3c;
  long local_38;

  lVar2 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  *(undefined4 *)(this + 0x9c) = 0;
  *(undefined8 *)(this + 0xa4) = 0;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar3 = GameLogicComponent::GetTileMap(this_00);
    iVar5 = *(int *)(lVar3 + 8);
    iVar6 = *(int *)(lVar3 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar5 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar6 * 32.0;
  }
  pcVar4 = *(code **)(*(long *)this + 0x30);
  lVar3 = GetCamera();
  local_40 = *(undefined4 *)(lVar3 + 0x20);
  local_3c = *(undefined4 *)(lVar3 + 0x24);
  (*pcVar4)(this,&local_40);
  GetCamera();
  WorldCamera::GetViewableWorldRect();
  iVar5 = 0xfa;
  do {
    uStack_78 = uStack_48;
    local_80 = local_50;
    Snowflake::Init((Snowflake *)&local_68,&local_80,0xffffffff);
    puVar1 = *(undefined8 **)(this + 0x128);
    if (puVar1 == *(undefined8 **)(this + 0x130)) {
      std::vector<Snowflake,std::allocator<Snowflake>>::_M_emplace_back_aux<Snowflake_const&>
                ((vector<Snowflake,std::allocator<Snowflake>> *)(this + 0x120),
                 (Snowflake *)&local_68);
    }
    else {
      *(undefined4 *)(puVar1 + 2) = local_58;
      puVar1[1] = uStack_60;
      *puVar1 = local_68;
      *(long *)(this + 0x128) = *(long *)(this + 0x128) + 0x14;
    }
    iVar5 = iVar5 + -1;
  } while (iVar5 != 0);
  if (lVar2 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
