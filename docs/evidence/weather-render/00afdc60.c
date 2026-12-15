/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Default::Init(bool) */

void __thiscall Background_Default::Init(Background_Default *this,bool param_1)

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

                    /* catch() { ... } // from try @ 00afa78c with catch @ 00afdc60 */
  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00afa7c8 with catch @ 00afdc68 */
  local_28 = ___stack_chk_guard;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00afdc8c to 00bfdc97 has its CatchHandler @ 00aff250 */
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
                    /* try { // try from 00afdcc4 to 00bfdcf3 has its CatchHandler @ 00afdcf8 */
    GetScreenRect();
    this_01 = *(Background_Clouds **)(this + 0xa0);
    iVar3 = 0x14;
    *(undefined8 *)(this + 0x38) = uStack_30;
    *(undefined8 *)(this + 0x30) = local_38;
    *(float *)(this + 0x3c) = *(float *)(this + 0x3c) * 1.25;
  }
  Background_Clouds::InitClouds(this_01,iVar3);
  GetScreenRect();
                    /* catch() { ... } // from try @ 00afdcc4 with catch @ 00afdcf8 */
                    /* catch() { ... } // from try @ 00afab14 with catch @ 00afdcfc */
                    /* catch() { ... } // from try @ 00afab28 with catch @ 00afdd04 */
                    /* catch() { ... } // from try @ 00afab3c with catch @ 00afdd0c */
                    /* catch() { ... } // from try @ 00afab50 with catch @ 00afdd14 */
  local_50 = (local_40 - local_48) * 0.0009765625;
  fStack_4c = (fStack_3c - fStack_44) * 0.0009765625;
                    /* catch() { ... } // from try @ 00afab64 with catch @ 00afdd1c */
  (**(code **)(*(long *)this + 0x30))(this,&local_50);
  if (lVar1 == local_28) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
