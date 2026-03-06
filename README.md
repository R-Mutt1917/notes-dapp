# 📝 Notes DApp -- Solana + Anchor

Un **CRUD de notas on-chain** construido en **Solana usando Anchor**.\
Permite crear, leer, actualizar y eliminar notas almacenadas
directamente en cuentas del programa.

Este proyecto demuestra conceptos fundamentales de desarrollo en Solana:

-   Program Derived Addresses (PDA)
-   Anchor Accounts
-   Validaciones on-chain
-   CRUD completo
-   Cliente en TypeScript usando Anchor

------------------------------------------------------------------------

# 🚀 Tecnologías utilizadas

-   Solana
-   Anchor Framework
-   Rust
-   TypeScript
-   @coral-xyz/anchor

------------------------------------------------------------------------

# 📂 Estructura del proyecto

    notes-dapp
    │
    ├─ programs/notes-dapp/src
    │  │
    │  ├─ instructions
    │  │  ├─ create_note.rs
    │  │  ├─ update_note.rs
    │  │  └─ delete_note.rs
    │  │
    │  ├─ state
    │  │  └─ note.rs
    │  │
    │  ├─ constants.rs
    │  ├─ errors.rs
    │  └─ lib.rs
    │
    ├─ client
    │  └─ client.ts
    │
    └─ README.md

------------------------------------------------------------------------

# 🧠 Arquitectura

Cada nota se guarda en una **cuenta PDA derivada de:**

    [NOTE_SEED, owner_pubkey, title]

Esto permite que:

-   Cada usuario tenga múltiples notas
-   Cada nota tenga una dirección determinística
-   No haya colisiones entre usuarios

------------------------------------------------------------------------

# 📦 Modelo de datos

Archivo:

    state/note.rs

``` rust
#[account]
pub struct NoteAccount {
    pub owner: Pubkey,
    pub title: String,
    pub content: String,
}
```

Espacio reservado para la cuenta:

``` rust
pub const INIT_SPACE: usize =
    8 + // discriminator
    32 + // owner
    4 + MAX_TITLE_LENGTH +
    4 + MAX_CONTENT_LENGTH;
```

------------------------------------------------------------------------

# ⚙️ Instrucciones del programa

## 1️⃣ Create Note

Crea una nueva nota en una PDA.

Archivo:

    instructions/create_note.rs

Valida:

-   tamaño del título
-   tamaño del contenido

Seeds:

    [NOTE_SEED, owner, title]

La cuenta se inicializa con:

    #[account(init)]

------------------------------------------------------------------------

## 2️⃣ Update Note

Permite modificar el contenido de una nota existente.

Archivo:

    instructions/update_note.rs

Restricciones:

    has_one = owner

Esto asegura que **solo el dueño pueda modificar la nota**.

------------------------------------------------------------------------

## 3️⃣ Delete Note

Elimina la cuenta de la nota.

Archivo:

    instructions/delete_note.rs

Anchor utiliza:

    close = owner

Esto:

-   cierra la cuenta
-   devuelve los lamports al dueño

------------------------------------------------------------------------

# 💻 Cliente en TypeScript

Archivo:

    client/client.ts

El cliente utiliza Anchor para interactuar con el programa.

Primero se deriva la PDA:

``` ts
const [notePDA] = anchor.web3.PublicKey.findProgramAddressSync(
  [
    Buffer.from(NOTE_SEED),
    provider.wallet.publicKey.toBuffer(),
    Buffer.from(title)
  ],
  program.programId
);
```

------------------------------------------------------------------------

# 🔄 Flujo CRUD completo

## Create

``` ts
await program.methods
  .createNote(title, content)
  .accounts({
    note: notePDA,
    owner: provider.wallet.publicKey,
    systemProgram: anchor.web3.SystemProgram.programId
  })
  .rpc();
```

## Read

``` ts
const account = await program.account.noteAccount.fetch(notePDA);
```

## Update

``` ts
await program.methods
  .updateNote(title, newContent)
  .accounts({
    note: notePDA,
    owner: provider.wallet.publicKey
  })
  .rpc();
```

## Delete

``` ts
await program.methods
  .deleteNote()
  .accounts({
    note: notePDA,
    owner: provider.wallet.publicKey
  })
  .rpc();
```

------------------------------------------------------------------------

# ▶️ Cómo ejecutar el proyecto

### 1️⃣ Instalar dependencias

    npm install

### 2️⃣ Build del programa

    anchor build

### 3️⃣ Deploy local

    anchor deploy

### 4️⃣ Ejecutar cliente

    anchor run client

------------------------------------------------------------------------

# 📌 Conceptos de Solana demostrados

Este proyecto utiliza conceptos fundamentales del desarrollo en Solana:

-   Program Derived Addresses (PDA)
-   Accounts en Anchor
-   Seeds y bumps
-   Validaciones on-chain
-   Cierre de cuentas
-   CRUD on-chain

------------------------------------------------------------------------

# 🧪 Resultado

  Operación   Estado
  ----------- --------
  Create      ✅
  Read        ✅
  Update      ✅
  Delete      ✅

------------------------------------------------------------------------

# 🔮 Posibles mejoras

-   Listar todas las notas de un usuario
-   Indexación por owner
-   Frontend con React + Solana Wallet Adapter
-   Tests automatizados con Anchor tests
-   Deploy en Devnet

------------------------------------------------------------------------

# 👨‍💻 Autor

Proyecto desarrollado como parte del **WayLearn ´s Solana LATAM Builders Program** desarrollo en Solana
usando Anchor.
