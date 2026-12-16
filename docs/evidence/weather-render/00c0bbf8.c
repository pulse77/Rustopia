/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Treasure::Init(bool) */

void __thiscall Background_Treasure::Init(Background_Treasure *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  GameLogicComponent *this_00;
  long lVar3;
  Background_Clouds *this_01;
  long lVar4;
  int iVar5;
  int iVar6;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  undefined8 uStack_88;
  undefined8 local_80;
  undefined8 uStack_78;
  float local_70;
  float fStack_6c;
  float local_68;
  float fStack_64;
  float local_60;
  float fStack_5c;
  undefined8 local_58;
  undefined8 uStack_50;
  long local_48;

  lVar2 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00c0b7f4 with catch @ 00c0bbfc */
  local_48 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar3 = GameLogicComponent::GetTileMap(this_00);
    iVar5 = *(int *)(lVar3 + 8);
    iVar6 = *(int *)(lVar3 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    this_01 = *(Background_Clouds **)(this + 0x120);
    *(float *)(this + 0x38) = (float)iVar5 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar6 * 32.0;
    iVar5 = 0x32;
  }
  else {
    GetScreenRect();
    this_01 = *(Background_Clouds **)(this + 0x120);
    iVar5 = 0x14;
    *(undefined8 *)(this + 0x38) = uStack_50;
    *(undefined8 *)(this + 0x30) = local_58;
    *(float *)(this + 0x3c) = *(float *)(this + 0x3c) * 1.25;
  }
  Background_Clouds::InitClouds(this_01,iVar5);
  GetScreenRect();
  local_70 = (local_60 - local_68) * 0.0009765625;
  fStack_6c = (fStack_5c - fStack_64) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_70);
  lVar4 = 0;
  lVar3 = 0;
  do {
    puVar1 = *(undefined8 **)(this + 0x1a8);
    if (puVar1 == *(undefined8 **)(this + 0x1b0)) {
      std::vector<TreasureHaze,std::allocator<TreasureHaze>>::_M_emplace_back_aux<TreasureHaze>
                ((vector<TreasureHaze,std::allocator<TreasureHaze>> *)(this + 0x1a0),
                 (TreasureHaze *)&local_b0);
    }
    else {
      puVar1[7] = uStack_78;
      puVar1[6] = local_80;
      puVar1[5] = uStack_88;
      puVar1[4] = local_90;
      puVar1[3] = uStack_98;
      puVar1[2] = local_a0;
      puVar1[1] = uStack_a8;
      *puVar1 = local_b0;
      *(long *)(this + 0x1a8) = *(long *)(this + 0x1a8) + 0x40;
    }
    TreasureHaze::Init((TreasureHaze *)(*(long *)(this + 0x1a0) + lVar4),this,true,(int)lVar3);
    lVar3 = lVar3 + 1;
    lVar4 = lVar4 + 0x40;
  } while (lVar3 != 0x1e);
  if (lVar2 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
