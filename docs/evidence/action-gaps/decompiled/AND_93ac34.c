
/* WARNING: Removing unreachable block (ram,0x0093b06c) */
/* WARNING: Removing unreachable block (ram,0x0093b08c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::Serialize(unsigned char*, int&, bool, World*, bool, unsigned short) */

void __thiscall
Tile::Serialize(Tile *this,uchar *param_1,int *param_2,bool param_3,World *param_4,bool param_5,
               ushort param_6)

{
  int iVar1;
  short sVar2;
  ushort uVar3;
  ushort uVar4;
  char cVar5;
  bool bVar6;
  undefined4 uVar7;
  long lVar8;
  long lVar9;
  long *plVar10;
  BaseApp *this_00;
  int *piVar11;
  TileExtra *this_01;
  long local_80;
  long local_78 [2];
  long local_68;
  
  lVar8 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  sVar2 = *(short *)(this + 4);
  uVar3 = *(ushort *)(this + 8);
                    /* try { // try from 0093ac84 to 00a3acc3 has its CatchHandler @ 0093ac84
                       catch() { ... } // from try @ 0093ac84 with catch @ 0093ac84
                       catch() { ... } // from try @ 0093ad14 with catch @ 0093ac84 */
  if (param_3) {
    *(short *)(param_1 + *param_2) = sVar2;
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
    *(undefined2 *)(param_1 + (iVar1 + 2)) = *(undefined2 *)(this + 6);
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
    *(undefined2 *)(param_1 + (iVar1 + 2)) = *(undefined2 *)(this + 0x5c);
                    /* try { // try from 0093acc4 to 00a3accf has its CatchHandler @ 0093ae28 */
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
    *(undefined2 *)(param_1 + (iVar1 + 2)) = *(undefined2 *)(this + 8);
    *param_2 = *param_2 + 2;
  }
  else {
    uVar4 = *(ushort *)(param_1 + *param_2);
    *(ushort *)(this + 4) = uVar4;
                    /* try { // try from 0093acf4 to 00a3ad13 has its CatchHandler @ 0093add8 */
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
    *(undefined2 *)(this + 6) = *(undefined2 *)(param_1 + (iVar1 + 2));
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
                    /* try { // try from 0093ad14 to 00a3aea7 has its CatchHandler @ 0093ac84 */
    *(undefined2 *)(this + 0x5c) = *(undefined2 *)(param_1 + (iVar1 + 2));
    iVar1 = *param_2;
    *param_2 = iVar1 + 2;
    *(undefined2 *)(this + 8) = *(undefined2 *)(param_1 + (iVar1 + 2));
    *param_2 = *param_2 + 2;
    lVar8 = GetItemInfoManager();
    if ((int)((ulong)(*(long *)(lVar8 + 0x10) - *(long *)(lVar8 + 8)) >> 3) * -0x5050505 <=
        (int)(uint)uVar4) {
      uVar4 = *(ushort *)(this + 4);
      FUN_010f1568(local_78,param_4 + 0x68);
      LogMsg("Illegal item %d in %s",(ulong)uVar4,local_78[0]);
      if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_78[0] + -8);
        do {
          iVar1 = *piVar11;
          cVar5 = '\x01';
          bVar6 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar6) {
            *piVar11 = iVar1 + -1;
            cVar5 = ExclusiveMonitorsStatus();
          }
        } while (cVar5 != '\0');
        if (iVar1 < 1) {
          operator_delete((undefined8 *)(local_78[0] + -0x18));
        }
      }
      *(undefined2 *)(this + 4) = 0;
      *(short *)(this + 0x4a) = g_soffset + *(short *)(this + 8);
    }
    uVar4 = *(ushort *)(this + 6);
    lVar9 = GetItemInfoManager();
                    /* catch() { ... } // from try @ 0093acf4 with catch @ 0093add8 */
    lVar8 = ___stack_chk_guard;
    if ((int)((ulong)(*(long *)(lVar9 + 0x10) - *(long *)(lVar9 + 8)) >> 3) * -0x5050505 <=
        (int)(uint)uVar4) {
      uVar4 = *(ushort *)(this + 6);
      FUN_010f1568(&local_80,param_4 + 0x68);
      LogMsg("Illegal item %d in %s",(ulong)uVar4,local_80);
      lVar8 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 0093acc4 with catch @ 0093ae28 */
      if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_80 + -8);
        do {
          iVar1 = *piVar11;
          cVar5 = '\x01';
          bVar6 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar6) {
            *piVar11 = iVar1 + -1;
            cVar5 = ExclusiveMonitorsStatus();
          }
        } while (cVar5 != '\0');
        if (iVar1 < 1) {
          operator_delete((undefined8 *)(local_80 + -0x18));
        }
      }
      *(undefined2 *)(this + 6) = 0;
    }
  }
  if (((byte)this[8] >> 1 & 1) != 0) {
    if (param_3) {
      *(undefined2 *)(param_1 + *param_2) = *(undefined2 *)(this + 0x5c);
    }
    else {
      *(undefined2 *)(this + 0x5c) = *(undefined2 *)(param_1 + *param_2);
    }
    *param_2 = *param_2 + 2;
  }
  if ((((param_6 != 0) || (param_5)) || (param_3)) || (*(short *)(this + 4) != 0x1c8)) {
    if (!param_3) {
      Set(this,*(ushort *)(this + 4),*(ushort *)(this + 0xe),param_4,true);
    }
    if (((byte)this[8] & 1) != 0) {
      this_01 = *(TileExtra **)(this + 0x28);
      if (this_01 == (TileExtra *)0x0) {
        this_01 = operator_new(0x100);
        TileExtra::TileExtra(this_01);
        *(TileExtra **)(this + 0x28) = this_01;
      }
      TileExtra::Serialize(this_01,param_1,param_2,param_3,param_4,param_5,this);
      plVar10 = *(long **)(this + 0x28);
      if (((char)plVar10[1] == '\0') && (!param_3)) {
        if (plVar10 != (long *)0x0) {
          (**(code **)(*plVar10 + 8))();
          *(undefined8 *)(this + 0x28) = 0;
        }
        uVar4 = *(ushort *)(this + 8);
        *(ushort *)(this + 8) = uVar4 & 0xfffe;
                    /* try { // try from 0093af64 to 00a3af73 has its CatchHandler @ 0093b130 */
        *(ushort *)(this + 0x4a) = *(short *)(this + 4) + (uVar4 & 0xfffe) + g_soffset;
      }
    }
                    /* try { // try from 0093af74 to 00a3b177 has its CatchHandler @ 0093aea8 */
    if (((sVar2 == 0x17c4) && (param_4 != (World *)0x0)) && (*(short *)(this + 4) != 0x17c4)) {
      World::OnRemoveContainmentNode(param_4,this);
    }
    if ((((uVar3 >> 6 & 1) == ((*(ushort *)(this + 8) >> 6 ^ 0xffff) & 1)) ||
        (*(int *)(this + 0x70) == 0)) &&
       ((sVar2 = *(short *)(this + 4), sVar2 == 0x180a || ((sVar2 == 0x2150 || (sVar2 == 0x1c22)))))
       ) {
      this_00 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(this_00);
      uVar7 = GetTick();
      *(undefined4 *)(this + 0x70) = uVar7;
    }
  }
  else {
    LogMsg("Found dice, removing");
                    /* try { // try from 0093aea8 to 00a3af63 has its CatchHandler @ 0093aea8
                       catch() { ... } // from try @ 0093aea8 with catch @ 0093aea8
                       catch() { ... } // from try @ 0093af74 with catch @ 0093aea8
                       catch() { ... } // from try @ 0093b184 with catch @ 0093aea8 */
    Set(this,0,0,param_4,true);
  }
  if (lVar8 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}


