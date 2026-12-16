/* WorldObject::Serialize(unsigned char*, int&, bool) */

void __thiscall WorldObject::Serialize(WorldObject *this,uchar *param_1,int *param_2,bool param_3)

{
  int iVar1;
  ushort uVar2;
  long lVar3;
  
  if (param_3) {
    *(undefined2 *)(param_1 + *param_2) = *(undefined2 *)(this + 0x10);
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
    *(undefined8 *)(param_1 + (iVar1 + 2)) = *(undefined8 *)(this + 8);
    iVar1 = *param_2;
    *param_2 = iVar1 + 8;
    *(WorldObject *)(param_1 + (iVar1 + 8)) = this[0x12];
    iVar1 = *param_2;
    *param_2 = iVar1 + 1;
    *(WorldObject *)(param_1 + (iVar1 + 1)) = this[0x13];
    iVar1 = *param_2;
    *param_2 = iVar1 + 1;
    *(undefined4 *)(param_1 + (iVar1 + 1)) = *(undefined4 *)(this + 0x14);
    *param_2 = *param_2 + 4;
  }
  else {
    uVar2 = *(ushort *)(param_1 + *param_2);
    *(ushort *)(this + 0x10) = uVar2;
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
    *(undefined8 *)(this + 8) = *(undefined8 *)(param_1 + (iVar1 + 2));
    iVar1 = *param_2;
    *param_2 = iVar1 + 8;
    this[0x12] = *(WorldObject *)(param_1 + (iVar1 + 8));
    iVar1 = *param_2;
    *param_2 = iVar1 + 1;
    this[0x13] = *(WorldObject *)(param_1 + (iVar1 + 1));
    iVar1 = *param_2;
    *param_2 = iVar1 + 1;
                    /* try { // try from 0094b35c to 00a4b38f has its CatchHandler @ 0094b35c
                       catch() { ... } // from try @ 0094b35c with catch @ 0094b35c
                       catch() { ... } // from try @ 0094b39c with catch @ 0094b35c */
    *(undefined4 *)(this + 0x14) = *(undefined4 *)(param_1 + (iVar1 + 1));
    *param_2 = *param_2 + 4;
    lVar3 = GetItemInfoManager();
    if ((int)((ulong)(*(long *)(lVar3 + 0x10) - *(long *)(lVar3 + 8)) >> 3) * -0x5050505 <=
        (int)(uint)uVar2) {
                    /* try { // try from 0094b390 to 00a4b39b has its CatchHandler @ 0094b3a8 */
      *(undefined2 *)(this + 0x10) = 2;
    }
  }
                    /* try { // try from 0094b39c to 00a4b3c3 has its CatchHandler @ 0094b35c */
  return;
}
