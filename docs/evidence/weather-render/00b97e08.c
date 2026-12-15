/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Pagoda::Init(bool) */

void __thiscall Background_Pagoda::Init(Background_Pagoda *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  GameLogicComponent *this_00;
  long lVar3;
  int iVar4;
  int iVar5;
  undefined8 uStack_70;
  undefined4 uStack_68;
  undefined4 local_64;
  undefined4 uStack_60;
  undefined8 uStack_5c;
  float local_50;
  float fStack_4c;
  float local_48;
  float fStack_44;
  float local_40;
  float fStack_3c;
  long local_38;

  lVar2 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar3 = GameLogicComponent::GetTileMap(this_00);
    iVar4 = *(int *)(lVar3 + 8);
    iVar5 = *(int *)(lVar3 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar4 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar5 * 32.0;
  }
  GetScreenRect();
  local_50 = (local_40 - local_48) * 0.0009765625;
  fStack_4c = (fStack_3c - fStack_44) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_50);
  iVar4 = 200;
  do {
    NightStar::Init((NightStar *)&uStack_70,*(int *)(this + 0x9c));
    puVar1 = *(undefined8 **)(this + 0x1f0);
    if (puVar1 == *(undefined8 **)(this + 0x1f8)) {
      std::vector<NightStar,std::allocator<NightStar>>::_M_emplace_back_aux<NightStar_const&>
                ((vector<NightStar,std::allocator<NightStar>> *)(this + 0x1e8),
                 (NightStar *)&uStack_70);
    }
    else {
      *(undefined8 *)((long)puVar1 + 0x14) = uStack_5c;
      *(ulong *)((long)puVar1 + 0xc) = CONCAT44(uStack_60,local_64);
      puVar1[1] = CONCAT44(local_64,uStack_68);
      *puVar1 = uStack_70;
      *(long *)(this + 0x1f0) = *(long *)(this + 0x1f0) + 0x1c;
    }
    iVar4 = iVar4 + -1;
  } while (iVar4 != 0);
  if (lVar2 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
