
/* Background_Pineapple::SetupFromTile(Tile*) */

void __thiscall Background_Pineapple::SetupFromTile(Background_Pineapple *this,Tile *param_1)

{
  uint uVar1;
  byte bVar2;
  uint uVar3;
  short sVar4;
  ItemInfoManager *pIVar5;
  int iVar6;
  long lVar7;
  uint uVar8;
  uint uVar9;
  uint uVar10;
  uint uVar11;
  
                    /* try { // try from 00b309d4 to 00c309e7 has its CatchHandler @ 00b31bb8 */
  if (((param_1 == (Tile *)0x0) || (*(long *)(param_1 + 0x28) == 0)) ||
     (sVar4 = Tile::GetItemID(param_1), sVar4 != 0xef8)) {
    uVar11 = 0;
    this[0xa2] = (Background_Pineapple)0x0;
    this[0xa0] = (Background_Pineapple)0x1;
    *(undefined4 *)(this + 0x9c) = 2;
    *(undefined4 *)(this + 0xb8) = 0x42480000;
    goto LAB_00b30a58;
  }
  lVar7 = *(long *)(param_1 + 0x28);
  bVar2 = *(byte *)(lVar7 + 9);
  this[0xa2] = (Background_Pineapple)(bVar2 >> 1 & 1);
  this[0xa0] = (Background_Pineapple)(bVar2 & 1);
  iVar6 = *(int *)(lVar7 + 0x34);
  *(int *)(this + 0x9c) = iVar6;
                    /* try { // try from 00b30a04 to 00c30a43 has its CatchHandler @ 00b3199c */
  if (iVar6 == 0) {
LAB_00b30a40:
    uVar11 = 0;
                    /* try { // try from 00b30a44 to 00c30a73 has its CatchHandler @ 00b30534 */
    *(undefined4 *)(this + 0x9c) = 2;
  }
  else {
    pIVar5 = (ItemInfoManager *)GetItemInfoManager();
    lVar7 = ItemInfoManager::GetItemByIDSafe(pIVar5,*(int *)(this + 0x9c));
    if (lVar7 == 0) goto LAB_00b30a40;
    uVar11 = *(uint *)(this + 0x9c);
  }
  *(float *)(this + 0xb8) = (float)*(int *)(*(long *)(param_1 + 0x28) + 0xc);
LAB_00b30a58:
  this[0xa1] = (Background_Pineapple)0x0;
  *(undefined4 *)(this + 0xb4) = 0;
  pIVar5 = (ItemInfoManager *)GetItemInfoManager();
  iVar6 = *(int *)(this + 0x9c);
  if ((uVar11 & 1) == 0) {
    iVar6 = iVar6 + 1;
  }
  lVar7 = ItemInfoManager::GetItemByIDSafe(pIVar5,iVar6);
                    /* try { // try from 00b30a74 to 00c30a87 has its CatchHandler @ 00b31bc0 */
  uVar1 = *(uint *)(lVar7 + 0x94);
  uVar11 = uVar1 >> 8 & 0xff;
  uVar3 = uVar1 >> 0x10 & 0xff;
  uVar1 = uVar1 >> 0x18;
  if (this[0xa2] != (Background_Pineapple)0x0) {
    uVar11 = uVar11 ^ 0xff;
    uVar3 = uVar3 ^ 0xff;
    uVar1 = uVar1 ^ 0xff;
  }
                    /* try { // try from 00b30a98 to 00c30aa3 has its CatchHandler @ 00b31bc8 */
  uVar10 = uVar11;
  uVar9 = uVar3;
  uVar8 = uVar1;
                    /* try { // try from 00b30aa4 to 00c30aaf has its CatchHandler @ 00b31c00 */
  if (((uVar11 < 0x14) && (uVar3 < 0x14)) && (uVar1 < 0x14)) {
    uVar10 = 0x14;
    if (uVar11 == 0) {
      uVar10 = uVar11;
    }
    uVar9 = 0x14;
    if (uVar3 == 0) {
      uVar9 = uVar3;
    }
                    /* try { // try from 00b30ac8 to 00c30adb has its CatchHandler @ 00b31c54 */
    uVar8 = 0x14;
    if (uVar1 == 0) {
      uVar8 = uVar1;
    }
    if ((uVar10 == uVar9) != uVar8) {
      uVar10 = 0x14;
      uVar9 = 0x14;
                    /* try { // try from 00b30ae0 to 00c30af3 has its CatchHandler @ 00b31814 */
      uVar8 = 0x14;
    }
  }
  *(uint *)(this + 0xac) = uVar10 << 8 | uVar9 << 0x10 | uVar8 << 0x18 | 0xff;
  uVar1 = *(uint *)(lVar7 + 0x98);
  uVar11 = uVar1 >> 8 & 0xff;
  uVar3 = uVar1 >> 0x10 & 0xff;
  uVar1 = uVar1 >> 0x18;
                    /* try { // try from 00b30b08 to 00c30b1b has its CatchHandler @ 00b31f14 */
  if (this[0xa2] != (Background_Pineapple)0x0) {
    uVar11 = uVar11 ^ 0xff;
    uVar3 = uVar3 ^ 0xff;
    uVar1 = uVar1 ^ 0xff;
  }
                    /* try { // try from 00b30b1c to 00c30b4b has its CatchHandler @ 00b31e94 */
  uVar10 = uVar11;
  uVar9 = uVar3;
  uVar8 = uVar1;
  if (((uVar11 < 0x14) && (uVar3 < 0x14)) && (uVar1 < 0x14)) {
    uVar10 = 0x14;
    if (uVar11 == 0) {
      uVar10 = uVar11;
    }
    uVar9 = 0x14;
    if (uVar3 == 0) {
      uVar9 = uVar3;
    }
    uVar8 = 0x14;
    if (uVar1 == 0) {
      uVar8 = uVar1;
    }
    if ((uVar10 == uVar9) != uVar8) {
      uVar10 = 0x14;
                    /* try { // try from 00b30b5c to 00c30b67 has its CatchHandler @ 00b316b0 */
      uVar9 = 0x14;
      uVar8 = 0x14;
    }
  }
                    /* try { // try from 00b30b68 to 00c30b7b has its CatchHandler @ 00b31c5c */
  *(uint *)(this + 0xb0) = uVar10 << 8 | uVar9 << 0x10 | uVar8 << 0x18 | 0xff;
                    /* try { // try from 00b30b7c to 00c30b8f has its CatchHandler @ 00b31c64 */
                    /* try { // try from 00b30b90 to 00c30bbb has its CatchHandler @ 00b3184c */
                    /* WARNING: Could not recover jumptable at 0x00b30b94. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(long *)this + 0x18))(this,1);
  return;
}

