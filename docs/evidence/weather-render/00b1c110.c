/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Warp::Init(bool) */

void __thiscall Background_Warp::Init(Background_Warp *this,bool param_1)

{
  undefined8 *puVar1;
  long lVar2;
  GameLogicComponent *this_00;
  long lVar3;
  int iVar4;
  int iVar5;
  undefined8 local_70;
  undefined8 uStack_68;
  undefined8 local_60;
  undefined8 uStack_58;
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
                    /* catch() { ... } // from try @ 00b1b938 with catch @ 00b1c144 */
    iVar4 = *(int *)(lVar3 + 8);
    iVar5 = *(int *)(lVar3 + 0xc);
                    /* catch() { ... } // from try @ 00b1b7a4 with catch @ 00b1c14c */
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar4 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar5 * 32.0;
  }
  GetScreenRect();
                    /* catch() { ... } // from try @ 00b1bb0c with catch @ 00b1c184 */
  local_50 = (local_40 - local_48) * 0.0009765625;
  fStack_4c = (fStack_3c - fStack_44) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_50);
  iVar4 = 200;
  do {
                    /* catch() { ... } // from try @ 00b1b7b4 with catch @ 00b1c1bc */
    WarpStar::Init((WarpStar *)&local_70,true);
    puVar1 = *(undefined8 **)(this + 0x178);
                    /* catch() { ... } // from try @ 00b1b7d0 with catch @ 00b1c1c4 */
    if (puVar1 == *(undefined8 **)(this + 0x180)) {
      std::vector<WarpStar,std::allocator<WarpStar>>::_M_emplace_back_aux<WarpStar_const&>
                ((vector<WarpStar,std::allocator<WarpStar>> *)(this + 0x170),(WarpStar *)&local_70);
    }
    else {
                    /* catch() { ... } // from try @ 00b1bb3c with catch @ 00b1c1cc */
      puVar1[3] = uStack_58;
      puVar1[2] = local_60;
      puVar1[1] = uStack_68;
      *puVar1 = local_70;
      *(long *)(this + 0x178) = *(long *)(this + 0x178) + 0x20;
    }
    iVar4 = iVar4 + -1;
  } while (iVar4 != 0);
                    /* catch() { ... } // from try @ 00b1b7ec with catch @ 00b1c204 */
  if (lVar2 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
