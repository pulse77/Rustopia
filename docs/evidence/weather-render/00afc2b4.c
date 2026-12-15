/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Night::Init(bool) */

void __thiscall Background_Night::Init(Background_Night *this,bool param_1)

{
  vector<NightStar,std::allocator<NightStar>> *this_00;
  long lVar1;
  GameLogicComponent *this_01;
  long lVar2;
  uint uVar3;
  undefined8 *puVar4;
  int iVar5;
  int iVar6;
  undefined4 local_90;
  undefined4 uStack_8c;
  undefined4 uStack_88;
  undefined4 uStack_84;
  undefined4 uStack_80;
  undefined8 uStack_7c;
  float local_70;
  float fStack_6c;
  float local_68;
  float fStack_64;
  float local_60;
  float fStack_5c;
  long local_58;

  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00afc2c0 to 00bfc2d3 has its CatchHandler @ 00afe640 */
  local_58 = ___stack_chk_guard;
  if (param_1) {
    this_01 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetTileMap(this_01);
    iVar5 = *(int *)(lVar2 + 8);
    iVar6 = *(int *)(lVar2 + 0xc);
                    /* try { // try from 00afc2fc to 00bfc307 has its CatchHandler @ 00afebd8 */
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar5 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar6 * 32.0;
  }
  GetScreenRect();
                    /* try { // try from 00afc334 to 00bfc363 has its CatchHandler @ 00afea70 */
  local_70 = (local_60 - local_68) * 0.0009765625;
  fStack_6c = (fStack_5c - fStack_64) * 0.0009765625;
  (**(code **)(*(long *)this + 0x30))(this,&local_70);
  uVar3 = *(uint *)(this + 0x9c);
  *(undefined8 *)(this + 0xa0) = 0x41c80000;
  this_00 = (vector<NightStar,std::allocator<NightStar>> *)(this + 0x1f8);
  if ((uVar3 & 0xfffffffe) == 0x10) {
    iVar5 = 100;
    while( true ) {
                    /* try { // try from 00afc384 to 00bfc397 has its CatchHandler @ 00afe6d4 */
      NightStar::Init((NightStar *)&local_90,uVar3);
      puVar4 = *(undefined8 **)(this + 0x200);
      if (puVar4 == *(undefined8 **)(this + 0x208)) {
        std::vector<NightStar,std::allocator<NightStar>>::_M_emplace_back_aux<NightStar_const&>
                  (this_00,(NightStar *)&local_90);
      }
      else {
                    /* try { // try from 00afc398 to 00bfc3db has its CatchHandler @ 00afda30 */
        *(undefined8 *)((long)puVar4 + 0x14) = uStack_7c;
        *(ulong *)((long)puVar4 + 0xc) = CONCAT44(uStack_80,uStack_84);
        puVar4[1] = CONCAT44(uStack_84,uStack_88);
        *puVar4 = CONCAT44(uStack_8c,local_90);
        *(long *)(this + 0x200) = *(long *)(this + 0x200) + 0x1c;
      }
      iVar5 = iVar5 + -1;
      if (iVar5 == 0) break;
                    /* try { // try from 00afc37c to 00bfc383 has its CatchHandler @ 00afd64c */
      uVar3 = *(uint *)(this + 0x9c);
    }
    iVar5 = 100;
    do {
      local_90 = 0xffffffff;
      uStack_84 = RandomRangeFloat(0.0,2.0);
      puVar4 = *(undefined8 **)(this + 0x200);
      if (puVar4 == *(undefined8 **)(this + 0x208)) {
        std::vector<NightStar,std::allocator<NightStar>>::_M_emplace_back_aux<NightStar_const&>
                  (this_00,(NightStar *)&local_90);
      }
      else {
        *(undefined8 *)((long)puVar4 + 0x14) = uStack_7c;
        *(ulong *)((long)puVar4 + 0xc) = CONCAT44(uStack_80,uStack_84);
                    /* try { // try from 00afc40c to 00bfc457 has its CatchHandler @ 00afd64c */
        puVar4[1] = CONCAT44(uStack_84,uStack_88);
        *puVar4 = CONCAT44(uStack_8c,local_90);
        *(long *)(this + 0x200) = *(long *)(this + 0x200) + 0x1c;
      }
      iVar5 = iVar5 + -1;
    } while (iVar5 != 0);
  }
  else {
    iVar5 = 200;
    while( true ) {
      NightStar::Init((NightStar *)&local_90,uVar3);
      puVar4 = *(undefined8 **)(this + 0x200);
      if (puVar4 == *(undefined8 **)(this + 0x208)) {
        std::vector<NightStar,std::allocator<NightStar>>::_M_emplace_back_aux<NightStar_const&>
                  (this_00,(NightStar *)&local_90);
      }
      else {
        *(undefined8 *)((long)puVar4 + 0x14) = uStack_7c;
        *(ulong *)((long)puVar4 + 0xc) = CONCAT44(uStack_80,uStack_84);
        puVar4[1] = CONCAT44(uStack_84,uStack_88);
        *puVar4 = CONCAT44(uStack_8c,local_90);
                    /* try { // try from 00afc474 to 00bfc47f has its CatchHandler @ 00afe6dc */
        *(long *)(this + 0x200) = *(long *)(this + 0x200) + 0x1c;
      }
                    /* try { // try from 00afc488 to 00bfc493 has its CatchHandler @ 00afe6e8 */
      iVar5 = iVar5 + -1;
      if (iVar5 == 0) break;
      uVar3 = *(uint *)(this + 0x9c);
    }
  }
                    /* try { // try from 00afc494 to 00bfdc8b has its CatchHandler @ 00afa53c */
  if (lVar1 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
