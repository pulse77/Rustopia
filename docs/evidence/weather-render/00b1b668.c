/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Undersea::Init(bool) */

void __thiscall Background_Undersea::Init(Background_Undersea *this,bool param_1)

{
  long lVar1;
  GameLogicComponent *this_00;
  long lVar2;
  int iVar3;
  int iVar4;
  float local_40;
  float fStack_3c;
  float local_38;
  float fStack_34;
  float local_30;
  float fStack_2c;
  long local_28;

  lVar1 = ___stack_chk_guard;
  local_28 = ___stack_chk_guard;
                    /* try { // try from 00b1b68c to 00c1b693 has its CatchHandler @ 00b1be10 */
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00b1b694 to 00c1b6a7 has its CatchHandler @ 00b1c05c */
    lVar2 = GameLogicComponent::GetTileMap(this_00);
    iVar3 = *(int *)(lVar2 + 8);
    iVar4 = *(int *)(lVar2 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar3 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar4 * 32.0;
  }
                    /* try { // try from 00b1b6c0 to 00c1b6d3 has its CatchHandler @ 00b1c0a4 */
  GetScreenRect();
                    /* try { // try from 00b1b6d4 to 00c1b6e7 has its CatchHandler @ 00b1c0f4 */
                    /* try { // try from 00b1b6e8 to 00c1b6fb has its CatchHandler @ 00b1c0fc */
  local_40 = (local_30 - local_38) * 0.0009765625;
  fStack_3c = (fStack_2c - fStack_34) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_40);
                    /* try { // try from 00b1b700 to 00c1b713 has its CatchHandler @ 00b1bf24 */
  *(undefined4 *)(this + 0x610) = 0;
  if (lVar1 == local_28) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
