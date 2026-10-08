
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ItemInfo::Serialize(unsigned char*, int&, bool, unsigned short, bool) */

void __thiscall
ItemInfo::Serialize(ItemInfo *this,uchar *param_1,int *param_2,bool param_3,ushort param_4,
                   bool param_5)

{
  string *psVar1;
  BattlePetDefList *this_00;
  long lVar2;
  int iVar3;
  int iVar4;
  ItemInfo *pIVar5;
  long lVar6;
  uint uVar7;
  char local_80 [24];
  long local_68;

  lVar2 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  if (param_3) {
    *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)this;
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    *(undefined2 *)(param_1 + (iVar3 + 4)) = *(undefined2 *)(this + 0x42);
  }
  else {
    *(undefined4 *)this = *(undefined4 *)(param_1 + *param_2);
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    *(undefined2 *)(this + 0x42) = *(undefined2 *)(param_1 + (iVar3 + 4));
  }
  iVar3 = *param_2 + 2;
  *param_2 = iVar3;
  if (param_3) {
    uVar7 = *(uint *)(this + 4);
    param_1[iVar3] = (uchar)uVar7;
    iVar3 = *param_2;
  }
  else {
    uVar7 = (uint)param_1[iVar3];
  }
  iVar3 = iVar3 + 1;
  *param_2 = iVar3;
  *(uint *)(this + 4) = uVar7 & 0xff;
  if (param_3) {
    uVar7 = *(uint *)(this + 8);
    param_1[iVar3] = (uchar)uVar7;
    iVar3 = *param_2;
  }
  else {
    uVar7 = (uint)param_1[iVar3];
  }
  *param_2 = iVar3 + 1;
  *(uint *)(this + 8) = uVar7 & 0xff;
  builtin_strncpy(local_80,"PBG892FXX982ABC*",0x11);
  if (param_4 < 3) {
    MemorySerialize((string *)(this + 0x10),param_1,param_2,param_3);
  }
  else {
    MemorySerializeStringEncrypted
              ((string *)(this + 0x10),param_1,param_2,param_3,*(int *)this,local_80);
  }
  MemorySerialize((string *)(this + 0x20),param_1,param_2,param_3);
  if (param_3) {
    *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x18);
  }
  else {
    *(undefined4 *)(this + 0x18) = *(undefined4 *)(param_1 + *param_2);
  }
  iVar3 = *param_2 + 4;
  *param_2 = iVar3;
  if (param_3) {
    uVar7 = *(uint *)(this + 0x28);
    param_1[iVar3] = (uchar)uVar7;
    iVar3 = *param_2;
  }
  else {
    uVar7 = (uint)param_1[iVar3];
  }
  iVar3 = iVar3 + 1;
  *param_2 = iVar3;
  *(uint *)(this + 0x28) = uVar7 & 0xff;
  if (param_3) {
    *(undefined4 *)(param_1 + iVar3) = *(undefined4 *)(this + 0x2c);
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    *(ItemInfo *)(param_1 + (iVar3 + 4)) = this[0x30];
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    *(ItemInfo *)(param_1 + (iVar3 + 1)) = this[0x31];
  }
  else {
    *(undefined4 *)(this + 0x2c) = *(undefined4 *)(param_1 + iVar3);
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    this[0x30] = *(ItemInfo *)(param_1 + (iVar3 + 4));
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    this[0x31] = *(ItemInfo *)(param_1 + (iVar3 + 1));
  }
  iVar3 = *param_2 + 1;
  *param_2 = iVar3;
  if (param_3) {
    uVar7 = *(uint *)(this + 0x34);
    param_1[iVar3] = (uchar)uVar7;
    iVar3 = *param_2;
  }
  else {
    uVar7 = (uint)param_1[iVar3];
  }
  iVar3 = iVar3 + 1;
  *param_2 = iVar3;
  *(uint *)(this + 0x34) = uVar7 & 0xff;
  if (param_3) {
    *(ItemInfo *)(param_1 + iVar3) = this[0x38];
  }
  else {
    this[0x38] = *(ItemInfo *)(param_1 + iVar3);
  }
  iVar3 = *param_2 + 1;
  *param_2 = iVar3;
  if (param_3) {
    uVar7 = *(uint *)(this + 0x3c);
    param_1[iVar3] = (uchar)uVar7;
    iVar3 = *param_2;
  }
  else {
    uVar7 = (uint)param_1[iVar3];
  }
  iVar3 = iVar3 + 1;
  *param_2 = iVar3;
  *(uint *)(this + 0x3c) = uVar7 & 0xff;
  if (param_3) {
    *(ItemInfo *)(param_1 + iVar3) = this[0x40];
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    *(undefined4 *)(param_1 + (iVar3 + 1)) = *(undefined4 *)(this + 0x88);
  }
  else {
    this[0x40] = *(ItemInfo *)(param_1 + iVar3);
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    *(undefined4 *)(this + 0x88) = *(undefined4 *)(param_1 + (iVar3 + 1));
  }
  iVar3 = *param_2 + 4;
  *param_2 = iVar3;
  if (param_3) {
    uVar7 = *(uint *)(this + 0x8c);
    param_1[iVar3] = (uchar)uVar7;
    iVar3 = *param_2;
  }
  else {
    uVar7 = (uint)param_1[iVar3];
  }
  iVar3 = iVar3 + 1;
  *param_2 = iVar3;
  *(uint *)(this + 0x8c) = uVar7 & 0xff;
  if (param_3) {
    *(undefined2 *)(param_1 + iVar3) = *(undefined2 *)(this + 0xb0);
    iVar3 = *param_2;
    *param_2 = iVar3 + 2;
    *(ItemInfo *)(param_1 + (iVar3 + 2)) = this[0xb2];
  }
  else {
    *(undefined2 *)(this + 0xb0) = *(undefined2 *)(param_1 + iVar3);
    iVar3 = *param_2;
    *param_2 = iVar3 + 2;
    this[0xb2] = *(ItemInfo *)(param_1 + (iVar3 + 2));
  }
  *param_2 = *param_2 + 1;
  MemorySerialize((string *)(this + 0xb8),param_1,param_2,param_3);
  if (param_3) {
    *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0xc0);
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    *(undefined4 *)(param_1 + (iVar3 + 4)) = *(undefined4 *)(this + 0xc4);
  }
  else {
    *(undefined4 *)(this + 0xc0) = *(undefined4 *)(param_1 + *param_2);
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    *(undefined4 *)(this + 0xc4) = *(undefined4 *)(param_1 + (iVar3 + 4));
  }
  iVar3 = *param_2;
  *param_2 = iVar3 + 4;
  if (param_4 < 4) {
    pIVar5 = (ItemInfo *)(param_1 + (iVar3 + 4));
    if (!param_3) goto LAB_00919cd8;
LAB_00919c34:
    *pIVar5 = this[0x90];
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    pIVar5 = (ItemInfo *)(param_1 + (iVar3 + 1));
LAB_00919cf4:
    *pIVar5 = this[0x91];
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    *(ItemInfo *)(param_1 + (iVar3 + 1)) = this[0x92];
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    *(ItemInfo *)(param_1 + (iVar3 + 1)) = this[0x93];
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    *(undefined4 *)(param_1 + (iVar3 + 1)) = *(undefined4 *)(this + 0x94);
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    *(undefined4 *)(param_1 + (iVar3 + 4)) = *(undefined4 *)(this + 0x98);
  }
  else {
    psVar1 = (string *)(this + 0xe0);
    MemorySerialize(psVar1,param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0xe8),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0xf0),param_1,param_2,param_3);
    if (4 < param_4) {
      MemorySerialize((string *)(this + 0xf8),param_1,param_2,param_3);
    }
    if (param_3) {
      pIVar5 = (ItemInfo *)(param_1 + *param_2);
      lVar2 = ___stack_chk_guard;
      goto LAB_00919c34;
    }
    if (*(long *)(*(long *)psVar1 + -0x18) != 0) {
      this_00 = (BattlePetDefList *)GetBattlePetDefList();
      lVar2 = BattlePetDefList::GetPetByItemID(this_00,*(int *)this);
      if ((lVar2 != 0) && ((!param_5 || (*(char *)(lVar2 + 0x78) != '\0')))) {
        FUN_010f16e8(lVar2 + 8,psVar1);
        FUN_010f16e8(lVar2 + 0x10,(string *)(this + 0xe8));
        FUN_010f16e8(lVar2 + 0x18,(string *)(this + 0xf0));
        if (4 < param_4) {
          FUN_010f16e8(lVar2 + 0x20,this + 0xf8);
        }
      }
    }
    pIVar5 = (ItemInfo *)(param_1 + *param_2);
    lVar2 = ___stack_chk_guard;
LAB_00919cd8:
    this[0x90] = *pIVar5;
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    pIVar5 = (ItemInfo *)(param_1 + (iVar3 + 1));
    if (param_3) goto LAB_00919cf4;
    this[0x91] = *pIVar5;
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    this[0x92] = *(ItemInfo *)(param_1 + (iVar3 + 1));
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    this[0x93] = *(ItemInfo *)(param_1 + (iVar3 + 1));
    iVar3 = *param_2;
    *param_2 = iVar3 + 1;
    *(undefined4 *)(this + 0x94) = *(undefined4 *)(param_1 + (iVar3 + 1));
    iVar3 = *param_2;
    *param_2 = iVar3 + 4;
    *(undefined4 *)(this + 0x98) = *(undefined4 *)(param_1 + (iVar3 + 4));
  }
  iVar4 = *param_2;
  iVar3 = iVar4 + 4;
  *param_2 = iVar3;
  if (param_5) {
    if (param_3) {
      (param_1 + iVar3)[0] = '\0';
      (param_1 + iVar3)[1] = '\0';
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      (param_1 + (iVar3 + 2))[0] = '\0';
      (param_1 + (iVar3 + 2))[1] = '\0';
      iVar4 = *param_2 + 2;
    }
    else {
      *param_2 = iVar4 + 6;
      iVar4 = iVar4 + 8;
    }
  }
  else {
    if (param_3) {
      *(undefined2 *)(param_1 + iVar3) = *(undefined2 *)(this + 0x9c);
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      *(undefined2 *)(param_1 + (iVar3 + 2)) = *(undefined2 *)(this + 0x9e);
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      *(ItemInfo *)(param_1 + (iVar3 + 2)) = this[0xa8];
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(undefined4 *)(param_1 + (iVar3 + 1)) = *(undefined4 *)(this + 0xa4);
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      *(undefined2 *)(param_1 + (iVar3 + 4)) = *(undefined2 *)(this + 0x84);
    }
    else {
      *(undefined2 *)(this + 0x9c) = *(undefined2 *)(param_1 + iVar3);
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      *(undefined2 *)(this + 0x9e) = *(undefined2 *)(param_1 + (iVar3 + 2));
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      this[0xa8] = *(ItemInfo *)(param_1 + (iVar3 + 2));
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(undefined4 *)(this + 0xa4) = *(undefined4 *)(param_1 + (iVar3 + 1));
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      *(undefined2 *)(this + 0x84) = *(undefined2 *)(param_1 + (iVar3 + 4));
    }
    iVar3 = *param_2 + 2;
    *param_2 = iVar3;
    if (param_3) {
      uVar7 = *(uint *)(this + 0xd0);
      param_1[iVar3] = (uchar)uVar7;
      iVar3 = *param_2;
    }
    else {
      uVar7 = (uint)param_1[iVar3];
    }
    *param_2 = iVar3 + 1;
    *(uint *)(this + 0xd0) = uVar7 & 0xff;
    MemorySerialize((string *)(this + 200),param_1,param_2,param_3);
    if (param_3) {
      *(undefined2 *)(param_1 + *param_2) = *(undefined2 *)(this + 0x102);
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      *(undefined4 *)(param_1 + (iVar3 + 2)) = *(undefined4 *)(this + 0x104);
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      *(ItemInfo *)(param_1 + (iVar3 + 4)) = this[0x100];
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(ItemInfo *)(param_1 + (iVar3 + 1)) = this[0x101];
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(ItemInfo *)(param_1 + (iVar3 + 1)) = this[0x108];
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(undefined2 *)(param_1 + (iVar3 + 1)) = *(undefined2 *)(this + 0x10e);
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      *(undefined4 *)(param_1 + (iVar3 + 2)) = *(undefined4 *)(this + 0x110);
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      *(ItemInfo *)(param_1 + (iVar3 + 4)) = this[0x10c];
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(ItemInfo *)(param_1 + (iVar3 + 1)) = this[0x10d];
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(ItemInfo *)(param_1 + (iVar3 + 1)) = this[0x114];
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(undefined4 *)(param_1 + (iVar3 + 1)) = *(undefined4 *)(this + 0xd8);
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      *(undefined4 *)(param_1 + (iVar3 + 4)) = *(undefined4 *)(this + 0xc);
    }
    else {
      *(undefined2 *)(this + 0x102) = *(undefined2 *)(param_1 + *param_2);
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      *(undefined4 *)(this + 0x104) = *(undefined4 *)(param_1 + (iVar3 + 2));
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      this[0x100] = *(ItemInfo *)(param_1 + (iVar3 + 4));
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      this[0x101] = *(ItemInfo *)(param_1 + (iVar3 + 1));
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      this[0x108] = *(ItemInfo *)(param_1 + (iVar3 + 1));
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(undefined2 *)(this + 0x10e) = *(undefined2 *)(param_1 + (iVar3 + 1));
      iVar3 = *param_2;
      *param_2 = iVar3 + 2;
      *(undefined4 *)(this + 0x110) = *(undefined4 *)(param_1 + (iVar3 + 2));
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      this[0x10c] = *(ItemInfo *)(param_1 + (iVar3 + 4));
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      this[0x10d] = *(ItemInfo *)(param_1 + (iVar3 + 1));
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      this[0x114] = *(ItemInfo *)(param_1 + (iVar3 + 1));
      iVar3 = *param_2;
      *param_2 = iVar3 + 1;
      *(undefined4 *)(this + 0xd8) = *(undefined4 *)(param_1 + (iVar3 + 1));
      iVar3 = *param_2;
      *param_2 = iVar3 + 4;
      *(undefined4 *)(this + 0xc) = *(undefined4 *)(param_1 + (iVar3 + 4));
    }
    iVar4 = *param_2 + 4;
    *param_2 = iVar4;
    if (param_4 < 6) goto LAB_0091a1b0;
    MemorySerialize((string *)(this + 0x120),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x128),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x130),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x138),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x140),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x148),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x150),param_1,param_2,param_3);
    MemorySerialize((string *)(this + 0x158),param_1,param_2,param_3);
    if (param_3) {
      *(undefined4 *)(param_1 + *param_2) = *(undefined4 *)(this + 0x160);
    }
    else {
      *(undefined4 *)(this + 0x160) = *(undefined4 *)(param_1 + *param_2);
    }
    iVar4 = *param_2 + 4;
  }
  *param_2 = iVar4;
LAB_0091a1b0:
  if (param_3) {
    *(undefined4 *)(param_1 + iVar4) = *(undefined4 *)(this + 0xa0);
  }
  else {
    *(undefined4 *)(this + 0xa0) = *(undefined4 *)(param_1 + iVar4);
  }
  iVar3 = *param_2 + 4;
  *param_2 = iVar3;
  if (6 < param_4) {
    if (param_3) {
      *(undefined4 *)(param_1 + iVar3) = *(undefined4 *)(this + 0x164);
    }
    else {
      *(undefined4 *)(this + 0x164) = *(undefined4 *)(param_1 + iVar3);
    }
    *param_2 = *param_2 + 4;
    MemorySerialize((string *)(this + 0x168),param_1,param_2,param_3);
    if (7 < param_4) {
      MemorySerialize((string *)(this + 0x178),param_1,param_2,param_3);
      MemorySerialize((string *)(this + 0x170),param_1,param_2,param_3);
      if (param_3) {
        *(undefined8 *)(param_1 + *param_2) = *(undefined8 *)(this + 0x180);
      }
      else {
        *(undefined8 *)(this + 0x180) = *(undefined8 *)(param_1 + *param_2);
      }
      iVar3 = *param_2 + 8;
      *param_2 = iVar3;
      if (8 < param_4) {
        if (param_3) {
          *(undefined4 *)(param_1 + iVar3) = *(undefined4 *)(this + 0x44);
        }
        else {
          *(undefined4 *)(this + 0x44) = *(undefined4 *)(param_1 + iVar3);
        }
        lVar6 = 0;
        iVar3 = *param_2 + 4;
        *param_2 = iVar3;
        do {
          if (param_3) {
            *(undefined4 *)(param_1 + iVar3) = *(undefined4 *)(this + lVar6 + 0x48);
          }
          else {
            *(undefined4 *)(this + lVar6 + 0x48) = *(undefined4 *)(param_1 + iVar3);
          }
          lVar6 = lVar6 + 4;
          iVar3 = *param_2 + 4;
          *param_2 = iVar3;
        } while (lVar6 != 0x3c);
        if (9 < param_4) {
          if (param_3) {
            *(undefined4 *)(param_1 + iVar3) = *(undefined4 *)(this + 0x188);
            iVar3 = *param_2;
            *param_2 = iVar3 + 4;
            *(undefined4 *)(param_1 + (iVar3 + 4)) = *(undefined4 *)(this + 0x18c);
          }
          else {
            *(undefined4 *)(this + 0x188) = *(undefined4 *)(param_1 + iVar3);
            iVar3 = *param_2;
            *param_2 = iVar3 + 4;
            *(undefined4 *)(this + 0x18c) = *(undefined4 *)(param_1 + (iVar3 + 4));
          }
          *param_2 = *param_2 + 4;
          if (10 < param_4) {
            MemorySerialize((string *)(this + 400),param_1,param_2,param_3);
          }
        }
      }
    }
  }
  *(uint *)(this + 0x118) =
       (int)*(ulong *)this + g_checksumBase + *(int *)(this + 8) +
       ((uint)(*(ulong *)this >> 0x1f) & 0xfffffffe) + *(int *)(this + 0x3c) + (int)(char)this[0x38]
       + (uint)*(ushort *)(this + 0x42);
  if (lVar2 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
