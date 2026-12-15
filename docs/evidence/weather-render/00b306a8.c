/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Pineapple::Init(bool) */

void __thiscall Background_Pineapple::Init(Background_Pineapple *this,bool param_1)

{
  undefined4 *puVar1;
  long lVar2;
  GameLogicComponent *this_00;
  long lVar3;
  code *pcVar4;
  int iVar5;
  int iVar6;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined4 local_90;
  undefined4 local_8c;
  undefined8 local_88;
  undefined8 local_80;
  undefined5 uStack_78;
  undefined3 uStack_73;
  float fStack_70;
  undefined1 uStack_6c;
  long local_68;

  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00b306b8 to 00c306cb has its CatchHandler @ 00b31ab8 */
                    /* try { // try from 00b306d0 to 00c306db has its CatchHandler @ 00b31ac0 */
  local_68 = ___stack_chk_guard;
                    /* try { // try from 00b306dc to 00c306ef has its CatchHandler @ 00b31ac8 */
  *(undefined4 *)(this + 0xa4) = 0;
  *(undefined8 *)(this + 0xbc) = 0;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar3 = GameLogicComponent::GetTileMap(this_00);
                    /* try { // try from 00b306f0 to 00c306fb has its CatchHandler @ 00b31ad0 */
    iVar5 = *(int *)(lVar3 + 8);
    iVar6 = *(int *)(lVar3 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar5 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar6 * 32.0;
  }
  pcVar4 = *(code **)(*(long *)this + 0x30);
  lVar3 = GetCamera();
  local_90 = *(undefined4 *)(lVar3 + 0x20);
                    /* try { // try from 00b3072c to 00c3073f has its CatchHandler @ 00b31b28 */
  local_8c = *(undefined4 *)(lVar3 + 0x24);
  (*pcVar4)(this,&local_90);
                    /* try { // try from 00b30740 to 00c30753 has its CatchHandler @ 00b31b30 */
  GetCamera();
  WorldCamera::GetViewableWorldRect();
                    /* try { // try from 00b30754 to 00c30767 has its CatchHandler @ 00b31b38 */
                    /* try { // try from 00b3076c to 00c3079b has its CatchHandler @ 00b318f4 */
  iVar5 = 0;
  *(undefined8 *)(this + 0xd0) = *(undefined8 *)(this + 200);
  do {
    local_88 = 0;
    uStack_a8 = uStack_98;
    local_b0 = local_a0;
                    /* WARNING: Load size is inaccurate */
    BkgdPineapple::Init(*(BkgdPineapple **)(this + 0xb8),&local_88,&local_b0,0xffffffff);
                    /* try { // try from 00b3079c to 00c307c7 has its CatchHandler @ 00b30534 */
    fStack_70 = ((float)iVar5 / 100.0) * 1.4 + 0.1;
    puVar1 = *(undefined4 **)(this + 0xd0);
    if (puVar1 == *(undefined4 **)(this + 0xd8)) {
      std::vector<BkgdPineapple,std::allocator<BkgdPineapple>>::
      _M_emplace_back_aux<BkgdPineapple_const&>
                ((vector<BkgdPineapple,std::allocator<BkgdPineapple>> *)(this + 200),
                 (BkgdPineapple *)&local_88);
    }
    else {
      *puVar1 = (undefined4)local_88;
                    /* try { // try from 00b307c8 to 00c307db has its CatchHandler @ 00b31b70 */
      puVar1[1] = local_88._4_4_;
      *(ulong *)((long)puVar1 + 0x15) = CONCAT17(uStack_6c,CONCAT43(fStack_70,uStack_73));
      *(ulong *)(puVar1 + 4) = CONCAT35(uStack_73,uStack_78);
      *(undefined8 *)(puVar1 + 2) = local_80;
                    /* try { // try from 00b307e0 to 00c307ff has its CatchHandler @ 00b3177c */
      *(long *)(this + 0xd0) = *(long *)(this + 0xd0) + 0x20;
    }
    iVar5 = iVar5 + 1;
                    /* try { // try from 00b30800 to 00c3083b has its CatchHandler @ 00b30534 */
  } while (iVar5 != 100);
  if (lVar2 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
