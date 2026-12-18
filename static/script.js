// ----------------------------------
// 1. BACKEND API URL
// ----------------------------------

const API_URL = "http://localhost:3000/items";


// ----------------------------------
// 2. GET ITEMS FROM BACKEND
// ----------------------------------

async function getItems() {

    const itemsList = document.getElementById("itemsList");

    itemsList.textContent = "Loading items...";

    try {

        const response = await fetch(API_URL);

        if (!response.ok) {
            throw new Error("Failed to fetch items");
        }

        const items = await response.json();

        displayItems(items);

    }

    catch (error) {

        itemsList.textContent = "Unable to load items. Check your backend.";

        console.error(error);

    }

}


// ----------------------------------
// 3. DISPLAY ITEMS
// ----------------------------------

function displayItems(items) {

    const itemsList = document.getElementById("itemsList");

    itemsList.replaceChildren();

    if (items.length === 0) {

        const emptyMessage = document.createElement("p");

        emptyMessage.className = "empty-message";

        emptyMessage.textContent = "No items available. Add your first item!";

        itemsList.appendChild(emptyMessage);

        return;

    }

    items.forEach(item => {

        const card = document.createElement("div");

        card.className = "item-card";

        const title = document.createElement("h3");
        title.textContent = item.name;

        const description = document.createElement("p");
        description.textContent = item.description || "No description provided";

        const id = document.createElement("p");
        id.className = "item-id";
        id.textContent = `Item ID: ${item.id}`;

        card.append(title, description, id);

        itemsList.appendChild(card);

    });

}


// ----------------------------------
// 4. ADD NEW ITEM
// ----------------------------------

const itemForm = document.getElementById("itemForm");

itemForm.addEventListener("submit", async function(event) {

    event.preventDefault();

    const name = document.getElementById("name").value.trim();

    const description = document.getElementById("description").value.trim();

    const message = document.getElementById("message");

    const submitButton = itemForm.querySelector("button");

    if (!name) {

        message.textContent = "Please enter an item name.";

        return;

    }

    submitButton.disabled = true;

    message.textContent = "Adding item...";

    try {

        const response = await fetch(API_URL, {

            method: "POST",

            headers: {
                "Content-Type": "application/json"
            },

            body: JSON.stringify({

                name: name,

                description: description || null

            })

        });


        if (!response.ok) {

            throw new Error("Failed to add item");

        }


        const newItem = await response.json();

        message.textContent = `Successfully added: ${newItem.name}`;

        itemForm.reset();

        // Refresh items from database

        await getItems();

    }

    catch (error) {

        message.textContent = "Error adding item. Please try again.";

        console.error(error);

    }

    finally {

        submitButton.disabled = false;

    }

});


// ----------------------------------
// 5. LOAD ITEMS WHEN PAGE OPENS
// ----------------------------------

getItems();