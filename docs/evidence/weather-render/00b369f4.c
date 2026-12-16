/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Wolf::Init(bool) */

void __thiscall Background_Wolf::Init(Background_Wolf *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  undefined8 *puVar3;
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

  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b35dfc with catch @ 00b36a04 */
                    /* catch() { ... } // from try @ 00b35e10 with catch @ 00b36a0c */
  local_38 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_00);
    iVar4 = *(int *)(lVar2 + 8);
    iVar5 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
                    /* catch() { ... } // from try @ 00b35e38 with catch @ 00b36a44 */
    *(float *)(this + 0x38) = (float)iVar4 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar5 * 32.0;
  }
  GetScreenRect();
                    /* catch() { ... } // from try @ 00b35e48 with catch @ 00b36a58 */
                    /* catch() { ... } // from try @ 00b35e5c with catch @ 00b36a60 */
  local_50 = (local_40 - local_48) * 0.0009765625;
  fStack_4c = (fStack_3c - fStack_44) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_50);
  iVar4 = 200;
  do {
                    /* catch() { ... } // from try @ 00b35ec4 with catch @ 00b36a98 */
    NightStar::Init((NightStar *)&uStack_70,0x16);
    puVar3 = *(undefined8 **)(this + 0x278);
    if (puVar3 == *(undefined8 **)(this + 0x280)) {
                    /* catch() { ... } // from try @ 00b35f88 with catch @ 00b36ad8 */
      std::vector<NightStar,std::allocator<NightStar>>::_M_emplace_back_aux<NightStar_const&>
                ((vector<NightStar,std::allocator<NightStar>> *)(this + 0x270),
                 (NightStar *)&uStack_70);
    }
    else {
      *(undefined8 *)((long)puVar3 + 0x14) = uStack_5c;
      *(ulong *)((long)puVar3 + 0xc) = CONCAT44(uStack_60,local_64);
      puVar3[1] = CONCAT44(local_64,uStack_68);
      *puVar3 = uStack_70;
      *(long *)(this + 0x278) = *(long *)(this + 0x278) + 0x1c;
                    /* catch() { ... } // from try @ 00b35f24 with catch @ 00b36ad0 */
    }
                    /* catch() { ... } // from try @ 00b35f9c with catch @ 00b36ae0 */
    iVar4 = iVar4 + -1;
  } while (iVar4 != 0);
  if (lVar1 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
