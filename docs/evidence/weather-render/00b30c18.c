
/* Background_Pineapple::SetupSpecific(int, bool, bool, float) */

void __thiscall
Background_Pineapple::SetupSpecific
          (Background_Pineapple *this,int param_1,bool param_2,bool param_3,float param_4)

{
  uint uVar1;
  uint uVar2;
  uint uVar3;
  bool bVar4;
  ItemInfoManager *pIVar5;
  long lVar6;
  int iVar7;
  uint uVar8;
  uint uVar9;
  uint uVar10;
  
                    /* try { // try from 00b30c2c to 00c30c57 has its CatchHandler @ 00b31884 */
  this[0xa0] = (Background_Pineapple)param_2;
  this[0xa2] = (Background_Pineapple)param_3;
  *(int *)(this + 0x9c) = param_1;
  if (param_1 != 0) {
    pIVar5 = (ItemInfoManager *)GetItemInfoManager();
    lVar6 = ItemInfoManager::GetItemByIDSafe(pIVar5,*(int *)(this + 0x9c));
    if (lVar6 != 0) {
                    /* try { // try from 00b30c58 to 00c30c6f has its CatchHandler @ 00b31cb4 */
      bVar4 = ((byte)this[0x9c] & 1) == 0;
      goto LAB_00b30c74;
    }
  }
  bVar4 = true;
  *(undefined4 *)(this + 0x9c) = 2;
LAB_00b30c74:
  *(float *)(this + 0xb8) = param_4;
  this[0xa1] = (Background_Pineapple)0x0;
  *(undefined4 *)(this + 0xb4) = 0;
  pIVar5 = (ItemInfoManager *)GetItemInfoManager();
  iVar7 = *(int *)(this + 0x9c);
  if (bVar4) {
    iVar7 = iVar7 + 1;
  }
  lVar6 = ItemInfoManager::GetItemByIDSafe(pIVar5,iVar7);
  uVar1 = *(uint *)(lVar6 + 0x94);
                    /* try { // try from 00b30c98 to 00c30ca3 has its CatchHandler @ 00b31f28 */
  uVar2 = uVar1 >> 8 & 0xff;
  uVar3 = uVar1 >> 0x10 & 0xff;
  uVar1 = uVar1 >> 0x18;
  if (this[0xa2] != (Background_Pineapple)0x0) {
    uVar2 = uVar2 ^ 0xff;
    uVar3 = uVar3 ^ 0xff;
    uVar1 = uVar1 ^ 0xff;
  }
  uVar10 = uVar2;
  uVar9 = uVar3;
  uVar8 = uVar1;
  if (((uVar2 < 0x14) && (uVar3 < 0x14)) && (uVar1 < 0x14)) {
                    /* try { // try from 00b30cd0 to 00c30cff has its CatchHandler @ 00b31f1c */
    uVar10 = 0x14;
    if (uVar2 == 0) {
      uVar10 = uVar2;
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
      uVar9 = 0x14;
      uVar8 = 0x14;
    }
  }
                    /* try { // try from 00b30d10 to 00c30d23 has its CatchHandler @ 00b31d48 */
  *(uint *)(this + 0xac) = uVar10 << 8 | uVar9 << 0x10 | uVar8 << 0x18 | 0xff;
  uVar1 = *(uint *)(lVar6 + 0x98);
  uVar2 = uVar1 >> 8 & 0xff;
  uVar3 = uVar1 >> 0x10 & 0xff;
  uVar1 = uVar1 >> 0x18;
                    /* try { // try from 00b30d28 to 00c30d57 has its CatchHandler @ 00b318bc */
  if (this[0xa2] != (Background_Pineapple)0x0) {
    uVar2 = uVar2 ^ 0xff;
    uVar3 = uVar3 ^ 0xff;
    uVar1 = uVar1 ^ 0xff;
  }
  uVar10 = uVar2;
  uVar9 = uVar3;
  uVar8 = uVar1;
  if (((uVar2 < 0x14) && (uVar3 < 0x14)) && (uVar1 < 0x14)) {
                    /* try { // try from 00b30d58 to 00c30d6f has its CatchHandler @ 00b31d50 */
    uVar10 = 0x14;
    if (uVar2 == 0) {
      uVar10 = uVar2;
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
      uVar9 = 0x14;
      uVar8 = 0x14;
    }
  }
                    /* try { // try from 00b30d98 to 00c30da3 has its CatchHandler @ 00b31f2c */
  *(uint *)(this + 0xb0) = uVar10 << 8 | uVar9 << 0x10 | uVar8 << 0x18 | 0xff;
                    /* WARNING: Could not recover jumptable at 0x00b30db4. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(long *)this + 0x18))(this,1);
  return;
}

